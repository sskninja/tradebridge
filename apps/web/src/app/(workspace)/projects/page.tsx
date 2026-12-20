"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { Plus } from "lucide-react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";
import { PageHeader } from "@/components/patterns/page-header";
import { StatusBadge } from "@/components/patterns/status-badge";
import { EmptyState } from "@/components/patterns/empty-state";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

interface TradeProject {
  id: string;
  project_reference: string | null;
  title: string;
  project_type: string;
  trade_direction: string;
  destination_country: string | null;
  status: string;
  updated_at: string;
}

export default function ProjectsPage() {
  const { activeOrgId } = useActiveOrg();
  const [projects, setProjects] = useState<TradeProject[]>([]);
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState("");

  const [title, setTitle] = useState("");
  const [projectRef, setProjectRef] = useState("");
  const [direction, setDirection] = useState<"IN_TO_EU" | "EU_TO_IN">("IN_TO_EU");
  const [destination, setDestination] = useState("DE");
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const loadProjects = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const params = new URLSearchParams();
      if (search.trim()) params.set("search", search.trim());
      if (statusFilter) params.set("status", statusFilter);

      const rows = await apiFetch<TradeProject[]>(
        `/v1/organisations/${activeOrgId}/trade-projects?${params.toString()}`,
        { accessToken: token }
      );
      setProjects(rows);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load projects");
    }
  }, [activeOrgId, search, statusFilter]);

  useEffect(() => {
    void loadProjects();
  }, [loadProjects]);

  async function handleCreate(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Select or create an organisation first.");
      return;
    }
    setError(null);
    setSubmitting(true);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/trade-projects`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          project_reference: projectRef || null,
          title,
          trade_direction: direction,
          destination_country: destination,
        }),
      });
      setTitle("");
      setProjectRef("");
      await loadProjects();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create project");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Trade Projects"
        description="Coordinate sourcing requirements, RFQs, supplier quotations, Purchase Orders, and shipments in one shared workspace."
      />

      {error && <Alert variant="destructive">{error}</Alert>}

      <Card>
        <CardHeader>
          <CardTitle>Create Trade Project</CardTitle>
        </CardHeader>
        <CardContent>
          <form onSubmit={handleCreate} className="grid gap-3 sm:grid-cols-5">
            <Input
              required
              placeholder="Project title *"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              className="sm:col-span-2"
            />
            <Input
              placeholder="Ref (e.g. PRJ-2026-01)"
              value={projectRef}
              onChange={(e) => setProjectRef(e.target.value)}
            />
            <Select
              value={direction}
              onChange={(e) =>
                setDirection(e.target.value as "IN_TO_EU" | "EU_TO_IN")
              }
            >
              <option value="IN_TO_EU">India → EU</option>
              <option value="EU_TO_IN">EU → India</option>
            </Select>
            <div className="flex gap-2">
              <Input
                maxLength={2}
                placeholder="Dest (DE)"
                value={destination}
                onChange={(e) => setDestination(e.target.value.toUpperCase())}
                className="w-20"
              />
              <Button type="submit" disabled={submitting} className="flex-1">
                <Plus className="h-4 w-4" />
                {submitting ? "Creating..." : "Create"}
              </Button>
            </div>
          </form>
        </CardContent>
      </Card>

      <Card>
        <CardContent className="grid gap-3 p-4 sm:grid-cols-2">
          <Input
            placeholder="Search projects..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
          <Select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value)}
          >
            <option value="">All statuses</option>
            <option value="DRAFT">DRAFT</option>
            <option value="ACTIVE">ACTIVE</option>
            <option value="COMPLETED">COMPLETED</option>
            <option value="CANCELLED">CANCELLED</option>
          </Select>
        </CardContent>
      </Card>

      {projects.length === 0 ? (
        <EmptyState
          title="No trade projects yet"
          description="Create your first trade project above to add product requirements, invite suppliers, and issue RFQs."
        />
      ) : (
        <Card>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Project</TableHead>
                <TableHead>Reference</TableHead>
                <TableHead>Direction</TableHead>
                <TableHead>Destination</TableHead>
                <TableHead>Status</TableHead>
                <TableHead className="text-right">Action</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {projects.map((p) => (
                <TableRow key={p.id}>
                  <TableCell className="font-medium">
                    <Link href={`/projects/${p.id}`} className="hover:underline">
                      {p.title}
                    </Link>
                  </TableCell>
                  <TableCell className="font-mono text-xs text-[var(--muted-foreground)]">
                    {p.project_reference ?? "—"}
                  </TableCell>
                  <TableCell>{p.trade_direction}</TableCell>
                  <TableCell>{p.destination_country ?? "—"}</TableCell>
                  <TableCell>
                    <StatusBadge status={p.status} />
                  </TableCell>
                  <TableCell className="text-right">
                    <Link
                      href={`/projects/${p.id}`}
                      className="text-xs font-medium text-[var(--muted-foreground)] hover:text-[var(--foreground)] hover:underline"
                    >
                      Workspace →
                    </Link>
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

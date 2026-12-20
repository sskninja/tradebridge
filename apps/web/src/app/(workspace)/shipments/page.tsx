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

interface Shipment {
  id: string;
  shipment_reference: string | null;
  transport_mode: string;
  shipment_status: string;
  origin_country: string | null;
  destination_country: string | null;
  estimated_arrival_at: string | null;
  updated_at: string;
}

export default function ShipmentsPage() {
  const { activeOrgId } = useActiveOrg();
  const [shipments, setShipments] = useState<Shipment[]>([]);
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState("");
  const [modeFilter, setModeFilter] = useState("");

  const [shipmentRef, setShipmentRef] = useState("");
  const [mode, setMode] = useState("SEA");
  const [origin, setOrigin] = useState("IN");
  const [dest, setDest] = useState("DE");
  const [error, setError] = useState<string | null>(null);

  const loadShipments = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const params = new URLSearchParams();
      if (search.trim()) params.set("search", search.trim());
      if (statusFilter) params.set("status", statusFilter);
      if (modeFilter) params.set("transport_mode", modeFilter);

      const rows = await apiFetch<Shipment[]>(
        `/v1/organisations/${activeOrgId}/shipments?${params.toString()}`,
        { accessToken: token }
      );
      setShipments(rows);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load shipments");
    }
  }, [activeOrgId, search, statusFilter, modeFilter]);

  useEffect(() => {
    void loadShipments();
  }, [loadShipments]);

  async function handleCreate(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Select or create an organisation first.");
      return;
    }
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/shipments`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          shipment_reference: shipmentRef,
          transport_mode: mode,
          origin_country: origin,
          destination_country: dest,
        }),
      });
      setShipmentRef("");
      await loadShipments();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create shipment");
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Shipments"
        description="Track India–EU shipments, manual milestones, landed freight costs, and delivery exceptions."
      />

      {error && <Alert variant="destructive">{error}</Alert>}

      <Card>
        <CardHeader>
          <CardTitle>Create Shipment</CardTitle>
        </CardHeader>
        <CardContent>
          <form onSubmit={handleCreate} className="grid gap-3 sm:grid-cols-5">
            <Input
              required
              placeholder="Shipment Ref (e.g. SHP-2026-01)"
              value={shipmentRef}
              onChange={(e) => setShipmentRef(e.target.value)}
              className="sm:col-span-2"
            />
            <Select value={mode} onChange={(e) => setMode(e.target.value)}>
              <option value="SEA">SEA</option>
              <option value="AIR">AIR</option>
              <option value="ROAD">ROAD</option>
              <option value="MULTIMODAL">MULTIMODAL</option>
            </Select>
            <div className="flex gap-2">
              <Input
                maxLength={2}
                placeholder="IN"
                value={origin}
                onChange={(e) => setOrigin(e.target.value.toUpperCase())}
              />
              <Input
                maxLength={2}
                placeholder="DE"
                value={dest}
                onChange={(e) => setDest(e.target.value.toUpperCase())}
              />
            </div>
            <Button type="submit">
              <Plus className="h-4 w-4" />
              Create
            </Button>
          </form>
        </CardContent>
      </Card>

      <Card>
        <CardContent className="grid gap-3 p-4 sm:grid-cols-3">
          <Input
            placeholder="Search shipment reference..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
          <Select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value)}
          >
            <option value="">All statuses</option>
            <option value="DRAFT">DRAFT</option>
            <option value="BOOKED">BOOKED</option>
            <option value="DISPATCHED">DISPATCHED</option>
            <option value="IN_TRANSIT">IN_TRANSIT</option>
            <option value="DELIVERED">DELIVERED</option>
          </Select>
          <Select
            value={modeFilter}
            onChange={(e) => setModeFilter(e.target.value)}
          >
            <option value="">All modes</option>
            <option value="SEA">SEA</option>
            <option value="AIR">AIR</option>
            <option value="ROAD">ROAD</option>
          </Select>
        </CardContent>
      </Card>

      {shipments.length === 0 ? (
        <EmptyState
          title="No shipments found"
          description="Create a shipment above or link one from an active Trade Project."
        />
      ) : (
        <Card>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Reference</TableHead>
                <TableHead>Mode</TableHead>
                <TableHead>Corridor</TableHead>
                <TableHead>Status</TableHead>
                <TableHead className="text-right">Action</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {shipments.map((s) => (
                <TableRow key={s.id}>
                  <TableCell className="font-mono text-xs font-medium">
                    <Link
                      href={`/shipments/${s.id}`}
                      className="hover:underline"
                    >
                      {s.shipment_reference ?? s.id.slice(0, 8)}
                    </Link>
                  </TableCell>
                  <TableCell>{s.transport_mode}</TableCell>
                  <TableCell>
                    {s.origin_country ?? "—"} → {s.destination_country ?? "—"}
                  </TableCell>
                  <TableCell>
                    <StatusBadge status={s.shipment_status} />
                  </TableCell>
                  <TableCell className="text-right">
                    <Link
                      href={`/shipments/${s.id}`}
                      className="text-xs font-medium text-[var(--muted-foreground)] hover:text-[var(--foreground)] hover:underline"
                    >
                      Timeline →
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

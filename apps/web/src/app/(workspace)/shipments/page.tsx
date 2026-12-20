"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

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
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">Shipments</h1>
        <p className="text-sm text-slate-600">
          Track India–EU shipments, manual milestones, transport costs, and delivery exceptions.
        </p>
      </div>

      <form
        onSubmit={handleCreate}
        className="grid gap-3 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-5"
      >
        <input
          required
          placeholder="Shipment Ref (e.g. SHP-2026-01)"
          value={shipmentRef}
          onChange={(e) => setShipmentRef(e.target.value)}
          className="sm:col-span-2 rounded border border-slate-300 px-3 py-2 text-sm"
        />
        <select
          value={mode}
          onChange={(e) => setMode(e.target.value)}
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="SEA">SEA</option>
          <option value="AIR">AIR</option>
          <option value="ROAD">ROAD</option>
          <option value="RAIL">RAIL</option>
          <option value="MULTIMODAL">MULTIMODAL</option>
          <option value="OTHER">OTHER</option>
        </select>
        <div className="flex gap-2">
          <input
            maxLength={2}
            value={origin}
            onChange={(e) => setOrigin(e.target.value.toUpperCase())}
            className="w-16 rounded border border-slate-300 px-2 py-2 text-sm"
          />
          <input
            maxLength={2}
            value={dest}
            onChange={(e) => setDest(e.target.value.toUpperCase())}
            className="w-16 rounded border border-slate-300 px-2 py-2 text-sm"
          />
        </div>
        <button
          type="submit"
          className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
        >
          Create Shipment
        </button>
        {error && (
          <p className="sm:col-span-5 rounded bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
      </form>

      <div className="grid gap-3 rounded-lg border border-slate-200 bg-white p-4 sm:grid-cols-3">
        <input
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Search reference or tracking..."
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        />
        <select
          value={statusFilter}
          onChange={(e) => setStatusFilter(e.target.value)}
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="">All Statuses</option>
          <option value="DRAFT">DRAFT</option>
          <option value="BOOKED">BOOKED</option>
          <option value="DISPATCHED">DISPATCHED</option>
          <option value="IN_TRANSIT">IN_TRANSIT</option>
          <option value="CUSTOMS_CLEARANCE">CUSTOMS_CLEARANCE</option>
          <option value="DELIVERED">DELIVERED</option>
          <option value="EXCEPTION">EXCEPTION</option>
        </select>
        <select
          value={modeFilter}
          onChange={(e) => setModeFilter(e.target.value)}
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="">All Modes</option>
          <option value="SEA">SEA</option>
          <option value="AIR">AIR</option>
          <option value="ROAD">ROAD</option>
        </select>
      </div>

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        {shipments.length === 0 ? (
          <p className="text-sm text-slate-500">No shipments recorded yet.</p>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                <th className="py-2">Reference</th>
                <th className="py-2">Mode</th>
                <th className="py-2">Corridor</th>
                <th className="py-2">Status</th>
                <th className="py-2">Updated</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {shipments.map((s) => (
                <tr key={s.id}>
                  <td className="py-2.5 font-medium text-slate-900">
                    <Link href={`/shipments/${s.id}`} className="hover:underline">
                      {s.shipment_reference ?? s.id}
                    </Link>
                  </td>
                  <td className="py-2.5 text-xs text-slate-600">
                    {s.transport_mode}
                  </td>
                  <td className="py-2.5 text-xs text-slate-600">
                    {s.origin_country ?? "—"} → {s.destination_country ?? "—"}
                  </td>
                  <td className="py-2.5">
                    <span className="rounded bg-slate-100 px-2 py-0.5 text-xs">
                      {s.shipment_status}
                    </span>
                  </td>
                  <td className="py-2.5 text-xs text-slate-500">
                    {new Date(s.updated_at).toLocaleDateString()}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}

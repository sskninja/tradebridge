"use client";

import { useCallback, useEffect, useState } from "react";
import { useParams } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface ShipmentView {
  id: string;
  shipment_reference: string | null;
  transport_mode: string;
  shipment_status: string;
  origin_country: string | null;
  destination_country: string | null;
  carrier_name: string | null;
  tracking_reference: string | null;
}

interface ShipmentEvent {
  id: string;
  event_type: string;
  event_description: string;
  location: string | null;
  occurred_at: string;
  source: string;
}

interface ShipmentCost {
  id: string;
  cost_category: string;
  amount: number;
  currency: string;
  is_estimated: boolean;
}

interface ShipmentException {
  id: string;
  exception_type: string;
  description: string;
  severity: string;
  resolution_status: string;
}

export default function ShipmentDetailPage() {
  const params = useParams<{ id: string }>();
  const { activeOrgId } = useActiveOrg();
  const [shipment, setShipment] = useState<ShipmentView | null>(null);
  const [events, setEvents] = useState<ShipmentEvent[]>([]);
  const [costs, setCosts] = useState<ShipmentCost[]>([]);
  const [exceptions, setExceptions] = useState<ShipmentException[]>([]);
  const [error, setError] = useState<string | null>(null);

  const [nextStatus, setNextStatus] = useState("IN_TRANSIT");
  const [eventType, setEventType] = useState("Departed Origin");
  const [eventDesc, setEventDesc] = useState("");
  const [eventLoc, setEventLoc] = useState("");

  const [costCat, setCostCat] = useState("FREIGHT");
  const [costAmt, setCostAmt] = useState("");
  const [costEst, setCostEst] = useState(true);

  const [excType, setExcType] = useState("Delayed departure");
  const [excDesc, setExcDesc] = useState("");
  const [excSev, setExcSev] = useState("MEDIUM");

  const loadAll = useCallback(async () => {
    if (!activeOrgId || !params.id) return;
    try {
      const token = await getAccessToken();
      const [s, ev, c, ex] = await Promise.all([
        apiFetch<ShipmentView>(
          `/v1/organisations/${activeOrgId}/shipments/${params.id}`,
          { accessToken: token }
        ),
        apiFetch<ShipmentEvent[]>(
          `/v1/organisations/${activeOrgId}/shipments/${params.id}/events`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<ShipmentCost[]>(
          `/v1/organisations/${activeOrgId}/shipments/${params.id}/costs`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<ShipmentException[]>(
          `/v1/organisations/${activeOrgId}/shipments/${params.id}/exceptions`,
          { accessToken: token }
        ).catch(() => []),
      ]);
      setShipment(s);
      setEvents(ev);
      setCosts(c);
      setExceptions(ex);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load shipment");
    }
  }, [activeOrgId, params.id]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  async function handleStatusUpdate() {
    if (!activeOrgId || !shipment) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/shipments/${shipment.id}/status`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({ shipment_status: nextStatus }),
      }
    );
    await loadAll();
  }

  async function handleAddEvent(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !shipment) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/shipments/${shipment.id}/events`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          event_type: eventType,
          event_description: eventDesc,
          location: eventLoc || null,
        }),
      }
    );
    setEventDesc("");
    setEventLoc("");
    await loadAll();
  }

  async function handleAddCost(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !shipment) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/shipments/${shipment.id}/costs`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          cost_category: costCat,
          amount: Number(costAmt),
          is_estimated: costEst,
        }),
      }
    );
    setCostAmt("");
    await loadAll();
  }

  async function handleAddException(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !shipment) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/shipments/${shipment.id}/exceptions`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          exception_type: excType,
          description: excDesc,
          severity: excSev,
        }),
      }
    );
    setExcDesc("");
    await loadAll();
  }

  if (!shipment) {
    return (
      <p className="text-sm text-slate-500">
        {error ?? "Loading shipment..."}
      </p>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">
            {shipment.shipment_reference ?? shipment.id}
          </h1>
          <p className="text-xs text-slate-600">
            {shipment.transport_mode} · {shipment.origin_country ?? "—"} →{" "}
            {shipment.destination_country ?? "—"} · Status:{" "}
            <strong>{shipment.shipment_status}</strong>
          </p>
        </div>
        <div className="flex gap-2">
          <select
            value={nextStatus}
            onChange={(e) => setNextStatus(e.target.value)}
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          >
            <option value="BOOKED">BOOKED</option>
            <option value="DISPATCHED">DISPATCHED</option>
            <option value="IN_TRANSIT">IN_TRANSIT</option>
            <option value="ARRIVED_AT_DESTINATION">ARRIVED_AT_DESTINATION</option>
            <option value="CUSTOMS_CLEARANCE">CUSTOMS_CLEARANCE</option>
            <option value="DELIVERED">DELIVERED</option>
            <option value="EXCEPTION">EXCEPTION</option>
          </select>
          <button
            type="button"
            onClick={handleStatusUpdate}
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
          >
            Update Status
          </button>
        </div>
      </div>

      {/* Milestone Timeline */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Milestone Timeline
        </h2>
        <ul className="divide-y divide-slate-100 text-xs">
          {events.map((ev) => (
            <li key={ev.id} className="flex items-center justify-between py-2">
              <div>
                <strong>{ev.event_type}</strong> — {ev.event_description}
                {ev.location ? ` (${ev.location})` : ""}
                <div className="text-[11px] text-slate-500">
                  {new Date(ev.occurred_at).toLocaleString()}
                </div>
              </div>
              <span className="rounded bg-slate-100 px-2 py-0.5 text-[11px]">
                {ev.source}
              </span>
            </li>
          ))}
        </ul>
        <form onSubmit={handleAddEvent} className="grid gap-2 sm:grid-cols-4">
          <input
            required
            value={eventType}
            onChange={(e) => setEventType(e.target.value)}
            placeholder="Milestone type"
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <input
            required
            value={eventDesc}
            onChange={(e) => setEventDesc(e.target.value)}
            placeholder="Description"
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <input
            value={eventLoc}
            onChange={(e) => setEventLoc(e.target.value)}
            placeholder="Location (e.g. Nhava Sheva)"
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <button
            type="submit"
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
          >
            Record Milestone
          </button>
        </form>
      </div>

      {/* Costs & Exceptions */}
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">
            Shipment Costs
          </h2>
          <ul className="divide-y divide-slate-100 text-xs">
            {costs.map((c) => (
              <li key={c.id} className="flex justify-between py-1.5">
                <span>
                  {c.cost_category} ({c.is_estimated ? "Estimated" : "Actual"})
                </span>
                <strong>
                  {c.amount} {c.currency}
                </strong>
              </li>
            ))}
          </ul>
          <form onSubmit={handleAddCost} className="flex flex-wrap gap-2">
            <select
              value={costCat}
              onChange={(e) => setCostCat(e.target.value)}
              className="rounded border border-slate-300 px-2 py-1.5 text-xs"
            >
              <option value="FREIGHT">FREIGHT</option>
              <option value="INSURANCE">INSURANCE</option>
              <option value="HANDLING">HANDLING</option>
              <option value="PORT_CHARGES">PORT_CHARGES</option>
              <option value="CUSTOMS_BROKERAGE">CUSTOMS_BROKERAGE</option>
            </select>
            <input
              type="number"
              step="0.01"
              required
              placeholder="Amount (EUR)"
              value={costAmt}
              onChange={(e) => setCostAmt(e.target.value)}
              className="w-28 rounded border border-slate-300 px-2 py-1.5 text-xs"
            />
            <label className="inline-flex items-center gap-1 text-xs">
              <input
                type="checkbox"
                checked={costEst}
                onChange={(e) => setCostEst(e.target.checked)}
              />
              Estimated
            </label>
            <button
              type="submit"
              className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
            >
              Add Cost
            </button>
          </form>
        </div>

        <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">Exceptions</h2>
          <ul className="divide-y divide-slate-100 text-xs">
            {exceptions.map((ex) => (
              <li key={ex.id} className="py-1.5">
                <div className="flex justify-between">
                  <strong>
                    {ex.exception_type} ({ex.severity})
                  </strong>
                  <span className="rounded bg-slate-100 px-1.5 py-0.5">
                    {ex.resolution_status}
                  </span>
                </div>
                <p className="text-slate-600">{ex.description}</p>
              </li>
            ))}
          </ul>
          <form onSubmit={handleAddException} className="space-y-2">
            <div className="flex gap-2">
              <input
                required
                value={excType}
                onChange={(e) => setExcType(e.target.value)}
                className="flex-1 rounded border border-slate-300 px-2 py-1.5 text-xs"
              />
              <select
                value={excSev}
                onChange={(e) => setExcSev(e.target.value)}
                className="rounded border border-slate-300 px-2 py-1.5 text-xs"
              >
                <option value="LOW">LOW</option>
                <option value="MEDIUM">MEDIUM</option>
                <option value="HIGH">HIGH</option>
                <option value="CRITICAL">CRITICAL</option>
              </select>
            </div>
            <div className="flex gap-2">
              <input
                required
                placeholder="Exception description"
                value={excDesc}
                onChange={(e) => setExcDesc(e.target.value)}
                className="flex-1 rounded border border-slate-300 px-2 py-1.5 text-xs"
              />
              <button
                type="submit"
                className="rounded bg-red-700 px-3 py-1.5 text-xs font-medium text-white"
              >
                Report
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}

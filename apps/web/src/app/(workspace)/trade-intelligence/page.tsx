"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { SourceProvenancePanel } from "@/components/source-provenance-panel";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface AgreementStatus {
  id: string;
  agreement_name: string;
  exporting_country: string;
  importing_country_or_region: string;
  legal_status: string;
  signed_at: string | null;
  last_verified_at: string | null;
  source_name: string | null;
  source_url: string | null;
}

interface TariffLookupResult {
  status: string;
  classification_system: string;
  classification_code: string;
  origin_country: string;
  destination_country: string;
  calculation_date: string;
  agreement_legal_status: string | null;
  preferential_applicable_now: boolean;
  effective_date: string | null;
  mfn_rate: { rate_value_pct: number | null; verification_status: string } | null;
  fta_scheduled_rate: {
    rate_value_pct: number | null;
    staging_category: string | null;
    verification_status: string;
  } | null;
  sources: Array<{ source_name: string; source_url: string }>;
  warnings: string[];
}

interface ProductOption {
  id: string;
  name: string;
}

interface SavedLandedCost {
  id: string;
  origin_country: string;
  destination_country: string;
  product_value: number;
  currency_code: string;
  duty_amount: number | null;
  import_vat_amount: number | null;
  estimated_landed_cost: number | null;
  calculation_status: string;
}

export default function TradeIntelligencePage() {
  const { activeOrgId } = useActiveOrg();
  const [agreements, setAgreements] = useState<AgreementStatus[]>([]);
  const [products, setProducts] = useState<ProductOption[]>([]);
  const [selectedProductId, setSelectedProductId] = useState("");
  const [productNote, setProductNote] = useState<string | null>(null);

  const [origin, setOrigin] = useState("IN");
  const [destination, setDestination] = useState("DE");
  const [system, setSystem] = useState("EU_CN");
  const [code, setCode] = useState("61091000");
  const [calcDate, setCalcDate] = useState("2026-12-20");
  const [lookupResult, setLookupResult] = useState<TariffLookupResult | null>(
    null
  );
  const [lookupError, setLookupError] = useState<string | null>(null);
  const [lookupLoading, setLookupLoading] = useState(false);

  // Landed-cost state
  const [goodsValue, setGoodsValue] = useState("1000");
  const [currency, setCurrency] = useState("EUR");
  const [freight, setFreight] = useState("150");
  const [insurance, setInsurance] = useState("50");
  const [otherCosts, setOtherCosts] = useState("25");
  const [basis, setBasis] = useState<"CIF" | "FOB">("CIF");
  const [dutyPct, setDutyPct] = useState("");
  const [vatPct, setVatPct] = useState("19");
  const [savedCalcs, setSavedCalcs] = useState<SavedLandedCost[]>([]);
  const [calcError, setCalcError] = useState<string | null>(null);

  const loadContext = useCallback(async () => {
    try {
      const token = await getAccessToken();
      if (!token) return;
      const ag = await apiFetch<AgreementStatus[]>(
        "/v1/trade-intelligence/agreement-status",
        { accessToken: token }
      ).catch(() => []);
      setAgreements(ag);

      if (activeOrgId) {
        const [prodRes, calcs] = await Promise.all([
          apiFetch<{ items: ProductOption[] }>(
            `/v1/organisations/${activeOrgId}/products?limit=50`,
            { accessToken: token }
          ).catch(() => ({ items: [] })),
          apiFetch<SavedLandedCost[]>(
            `/v1/organisations/${activeOrgId}/landed-cost-calculations`,
            { accessToken: token }
          ).catch(() => []),
        ]);
        setProducts(prodRes.items);
        setSavedCalcs(calcs);
      }
    } catch {
      // Handled per-section
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadContext();
  }, [loadContext]);

  async function handleProductSelect(productId: string) {
    setSelectedProductId(productId);
    setProductNote(null);
    if (!productId || !activeOrgId) return;
    try {
      const token = await getAccessToken();
      const cls = await apiFetch<
        Array<{ classification_system: string; classification_code: string | null }>
      >(
        `/v1/organisations/${activeOrgId}/products/${productId}/classifications`,
        { accessToken: token }
      );
      if (cls.length > 0 && cls[0].classification_code) {
        setSystem(cls[0].classification_system);
        setCode(cls[0].classification_code);
      } else {
        setProductNote(
          "Selected product has no classification record yet. Add one in Product Master rather than guessing a code."
        );
      }
    } catch {
      setProductNote("Could not load product classifications.");
    }
  }

  async function handleLookup(e: React.FormEvent) {
    e.preventDefault();
    setLookupError(null);
    setLookupLoading(true);
    try {
      const token = await getAccessToken();
      const params = new URLSearchParams({
        origin_country: origin,
        destination_country: destination,
        classification_system: system,
        classification_code: code,
        date: calcDate,
      });
      const res = await apiFetch<TariffLookupResult>(
        `/v1/trade-intelligence/tariffs/lookup?${params.toString()}`,
        { accessToken: token }
      );
      setLookupResult(res);
    } catch (err) {
      setLookupError(err instanceof Error ? err.message : "Lookup failed");
    } finally {
      setLookupLoading(false);
    }
  }

  async function handleSaveLandedCost(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !selectedProductId) {
      setCalcError("Select an organisation and a product first.");
      return;
    }
    setCalcError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/landed-cost-calculations`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            product_id: selectedProductId,
            origin_country: origin,
            destination_country: destination,
            product_value: Number(goodsValue),
            currency_code: currency,
            freight_cost: Number(freight),
            insurance_cost: Number(insurance),
            other_costs: Number(otherCosts),
            valuation_basis: basis,
            verified_duty_rate_pct: dutyPct ? Number(dutyPct) : null,
            verified_vat_rate_pct: vatPct ? Number(vatPct) : null,
          }),
        }
      );
      await loadContext();
    } catch (err) {
      setCalcError(err instanceof Error ? err.message : "Calculation failed");
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">
          Trade Intelligence & Tariff Engine
        </h1>
        <p className="text-sm text-slate-600">
          Deterministic MFN vs. India–EU FTA tariff lookup, legal applicability checks, and landed-cost calculator.
        </p>
      </div>

      {/* Overview */}
      <div className="rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Agreement Legal Status & Data Scope
        </h2>
        {agreements.length === 0 ? (
          <p className="mt-2 text-xs text-slate-500">
            EU–India FTA status: SIGNED (2026-12-16; entry-into-force pending verification). Supported corridors: IN → EU member states & EU → IN.
          </p>
        ) : (
          <div className="mt-2 space-y-1 text-xs text-slate-700">
            {agreements.map((a) => (
              <div key={a.id} className="flex flex-wrap items-center justify-between gap-2">
                <span>
                  <strong>{a.agreement_name}</strong> ({a.exporting_country} ↔{" "}
                  {a.importing_country_or_region}) — Status:{" "}
                  <span className="rounded bg-amber-100 px-1.5 py-0.5 font-medium text-amber-800">
                    {a.legal_status}
                  </span>
                  {a.signed_at ? ` · Signed ${a.signed_at}` : ""}
                </span>
                {a.source_url && (
                  <a
                    href={a.source_url}
                    target="_blank"
                    rel="noreferrer"
                    className="underline"
                  >
                    {a.source_name ?? "Official Source"}
                  </a>
                )}
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Product-linked Tariff Lookup */}
      <div className="space-y-4 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">Tariff Lookup</h2>

        {products.length > 0 && (
          <div>
            <label className="block text-xs font-medium text-slate-700">
              Pre-fill from Product Master (Optional)
            </label>
            <select
              value={selectedProductId}
              onChange={(e) => handleProductSelect(e.target.value)}
              className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm sm:w-96"
            >
              <option value="">-- Select product --</option>
              {products.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
            {productNote && (
              <p className="mt-1 text-xs text-amber-700">{productNote}</p>
            )}
          </div>
        )}

        <form onSubmit={handleLookup} className="grid gap-3 sm:grid-cols-5">
          <input
            maxLength={2}
            value={origin}
            onChange={(e) => setOrigin(e.target.value.toUpperCase())}
            placeholder="Origin (IN)"
            className="rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
          <input
            maxLength={2}
            value={destination}
            onChange={(e) => setDestination(e.target.value.toUpperCase())}
            placeholder="Dest (DE)"
            className="rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
          <select
            value={system}
            onChange={(e) => setSystem(e.target.value)}
            className="rounded-md border border-slate-300 px-3 py-2 text-sm"
          >
            <option value="EU_CN">EU_CN</option>
            <option value="EU_TARIC">EU_TARIC</option>
            <option value="ITC_HS">ITC_HS</option>
            <option value="HS">HS</option>
          </select>
          <input
            value={code}
            onChange={(e) => setCode(e.target.value)}
            placeholder="Code"
            className="rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
          <div className="flex gap-2">
            <input
              type="date"
              value={calcDate}
              onChange={(e) => setCalcDate(e.target.value)}
              className="flex-1 rounded-md border border-slate-300 px-2 py-2 text-xs"
            />
            <button
              type="submit"
              disabled={lookupLoading}
              className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
            >
              {lookupLoading ? "..." : "Lookup"}
            </button>
          </div>
        </form>

        {lookupError && (
          <p className="rounded bg-red-50 px-3 py-2 text-xs text-red-700">
            {lookupError}
          </p>
        )}

        {lookupResult && (
          <div className="space-y-3 border-t border-slate-100 pt-4 text-sm">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="font-semibold">
                Status: {lookupResult.status}
              </span>
              <span className="rounded bg-slate-100 px-2 py-0.5 text-xs">
                Preferential Currently Applicable:{" "}
                {lookupResult.preferential_applicable_now ? "YES" : "NO"}
              </span>
            </div>
            <div className="grid gap-3 sm:grid-cols-2">
              <div className="rounded border border-slate-200 p-3">
                <p className="text-xs text-slate-500">MFN Rate</p>
                <p className="font-medium">
                  {lookupResult.mfn_rate?.rate_value_pct !== null &&
                  lookupResult.mfn_rate?.rate_value_pct !== undefined
                    ? `${lookupResult.mfn_rate.rate_value_pct}%`
                    : "DATA_UNAVAILABLE"}
                </p>
              </div>
              <div className="rounded border border-slate-200 p-3">
                <p className="text-xs text-slate-500">FTA Scheduled Rate</p>
                <p className="font-medium">
                  {lookupResult.fta_scheduled_rate?.rate_value_pct !== null &&
                  lookupResult.fta_scheduled_rate?.rate_value_pct !== undefined
                    ? `${lookupResult.fta_scheduled_rate.rate_value_pct}%`
                    : "DATA_UNAVAILABLE"}
                </p>
              </div>
            </div>
            {lookupResult.warnings.length > 0 && (
              <ul className="list-disc pl-5 text-xs text-amber-700">
                {lookupResult.warnings.map((w, i) => (
                  <li key={i}>{w}</li>
                ))}
              </ul>
            )}
          </div>
        )}
      </div>

      {/* Landed-Cost Calculator */}
      <div className="space-y-4 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Landed-Cost Calculator (Decimal-Safe Estimate)
        </h2>
        <form onSubmit={handleSaveLandedCost} className="grid gap-3 sm:grid-cols-4">
          <div>
            <label className="block text-xs text-slate-600">Goods Value</label>
            <input
              type="number"
              step="0.01"
              value={goodsValue}
              onChange={(e) => setGoodsValue(e.target.value)}
              className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
            />
          </div>
          <div>
            <label className="block text-xs text-slate-600">Currency</label>
            <input
              maxLength={3}
              value={currency}
              onChange={(e) => setCurrency(e.target.value.toUpperCase())}
              className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
            />
          </div>
          <div>
            <label className="block text-xs text-slate-600">Freight</label>
            <input
              type="number"
              step="0.01"
              value={freight}
              onChange={(e) => setFreight(e.target.value)}
              className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
            />
          </div>
          <div>
            <label className="block text-xs text-slate-600">Insurance</label>
            <input
              type="number"
              step="0.01"
              value={insurance}
              onChange={(e) => setInsurance(e.target.value)}
              className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
            />
          </div>
          <div>
            <label className="block text-xs text-slate-600">Other Costs</label>
            <input
              type="number"
              step="0.01"
              value={otherCosts}
              onChange={(e) => setOtherCosts(e.target.value)}
              className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
            />
          </div>
          <div>
            <label className="block text-xs text-slate-600">
              Customs Valuation Basis
            </label>
            <select
              value={basis}
              onChange={(e) => setBasis(e.target.value as "CIF" | "FOB")}
              className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
            >
              <option value="CIF">CIF (Goods + Freight + Insurance)</option>
              <option value="FOB">FOB (Goods Value Only)</option>
            </select>
          </div>
          <div>
            <label className="block text-xs text-slate-600">
              Verified Duty % (Optional)
            </label>
            <input
              type="number"
              step="0.01"
              value={dutyPct}
              onChange={(e) => setDutyPct(e.target.value)}
              placeholder="Leave blank if unverified"
              className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
            />
          </div>
          <div>
            <label className="block text-xs text-slate-600">
              Verified Import VAT %
            </label>
            <input
              type="number"
              step="0.01"
              value={vatPct}
              onChange={(e) => setVatPct(e.target.value)}
              className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
            />
          </div>
          <div className="sm:col-span-4">
            <button
              type="submit"
              className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
            >
              Calculate & Save Landed Cost
            </button>
          </div>
        </form>
        {calcError && (
          <p className="rounded bg-red-50 px-3 py-2 text-xs text-red-700">
            {calcError}
          </p>
        )}

        {savedCalcs.length > 0 && (
          <table className="w-full text-left text-xs">
            <thead className="border-b border-slate-200 text-slate-500">
              <tr>
                <th className="py-2">Corridor</th>
                <th className="py-2">Goods Value</th>
                <th className="py-2">Duty</th>
                <th className="py-2">VAT</th>
                <th className="py-2">Landed Cost</th>
                <th className="py-2">Status</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {savedCalcs.map((c) => (
                <tr key={c.id}>
                  <td className="py-2">
                    {c.origin_country} → {c.destination_country}
                  </td>
                  <td className="py-2">
                    {c.product_value} {c.currency_code}
                  </td>
                  <td className="py-2">{c.duty_amount ?? "—"}</td>
                  <td className="py-2">{c.import_vat_amount ?? "—"}</td>
                  <td className="py-2 font-medium">
                    {c.estimated_landed_cost ?? "—"}
                  </td>
                  <td className="py-2">{c.calculation_status}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      <SourceProvenancePanel category="TARIFF" />
    </div>
  );
}

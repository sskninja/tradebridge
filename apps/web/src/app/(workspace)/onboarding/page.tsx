"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken, type Organisation } from "@/lib/use-active-org";

const ORG_TYPES = [
  { value: "EXPORTER", label: "Exporter" },
  { value: "IMPORTER", label: "Importer" },
  { value: "MANUFACTURER", label: "Manufacturer" },
  { value: "TRADING_COMPANY", label: "Trading Company" },
  { value: "LOGISTICS_PROVIDER", label: "Logistics Provider" },
  { value: "BOTH", label: "Exporter & Importer" },
  { value: "OTHER", label: "Other" },
];

export default function OnboardingPage() {
  const router = useRouter();
  const [mode, setMode] = useState<"create" | "invite">("create");
  const [name, setName] = useState("");
  const [legalName, setLegalName] = useState("");
  const [orgType, setOrgType] = useState("EXPORTER");
  const [countryCode, setCountryCode] = useState("IN");
  const [businessEmail, setBusinessEmail] = useState("");
  const [website, setWebsite] = useState("");
  const [inviteToken, setInviteToken] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  async function handleCreateOrg(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      const token = await getAccessToken();
      const org = await apiFetch<Organisation>("/v1/organisations", {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          name,
          legal_name: legalName || null,
          org_type: orgType,
          country_code: countryCode.trim().toUpperCase(),
          business_email: businessEmail || null,
          website: website || null,
        }),
      });
      if (typeof window !== "undefined") {
        window.localStorage.setItem("tradebridge_active_org_id", org.id);
      }
      router.push("/dashboard");
      router.refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create organisation");
    } finally {
      setLoading(false);
    }
  }

  function handleGoAcceptInvite(e: React.FormEvent) {
    e.preventDefault();
    if (!inviteToken.trim()) {
      setError("Enter your invitation token.");
      return;
    }
    router.push(`/invitations/accept?token=${encodeURIComponent(inviteToken.trim())}`);
  }

  return (
    <div className="mx-auto max-w-2xl space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">
          Organisation Onboarding
        </h1>
        <p className="text-sm text-slate-600">
          Create your company workspace or accept an invitation to join an existing organisation.
        </p>
      </div>

      <div className="flex gap-2">
        <button
          type="button"
          onClick={() => {
            setMode("create");
            setError(null);
          }}
          className={`rounded-md px-4 py-2 text-sm font-medium ${
            mode === "create"
              ? "bg-slate-900 text-white"
              : "border border-slate-300 bg-white text-slate-700"
          }`}
        >
          Create an Organisation
        </button>
        <button
          type="button"
          onClick={() => {
            setMode("invite");
            setError(null);
          }}
          className={`rounded-md px-4 py-2 text-sm font-medium ${
            mode === "invite"
              ? "bg-slate-900 text-white"
              : "border border-slate-300 bg-white text-slate-700"
          }`}
        >
          Accept an Invitation
        </button>
      </div>

      {mode === "create" ? (
        <form
          onSubmit={handleCreateOrg}
          className="grid gap-4 rounded-lg border border-slate-200 bg-white p-6 sm:grid-cols-2"
        >
          <div>
            <label className="block text-xs font-medium text-slate-700">
              Organisation Name *
            </label>
            <input
              type="text"
              required
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="e.g. Tiruppur Cottons"
              className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700">
              Legal Name (Optional)
            </label>
            <input
              type="text"
              value={legalName}
              onChange={(e) => setLegalName(e.target.value)}
              placeholder="e.g. Tiruppur Cottons Pvt Ltd"
              className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700">
              Organisation Type *
            </label>
            <select
              value={orgType}
              onChange={(e) => setOrgType(e.target.value)}
              className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
            >
              {ORG_TYPES.map((t) => (
                <option key={t.value} value={t.value}>
                  {t.label}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700">
              Country Code (ISO 2-letter) *
            </label>
            <input
              type="text"
              maxLength={2}
              required
              value={countryCode}
              onChange={(e) => setCountryCode(e.target.value.toUpperCase())}
              placeholder="IN, DE, FR, US..."
              className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700">
              Business Email (Optional)
            </label>
            <input
              type="email"
              value={businessEmail}
              onChange={(e) => setBusinessEmail(e.target.value)}
              className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700">
              Website (Optional)
            </label>
            <input
              type="url"
              value={website}
              onChange={(e) => setWebsite(e.target.value)}
              placeholder="https://example.com"
              className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </div>

          {error && (
            <p className="sm:col-span-2 rounded-md bg-red-50 px-3 py-2 text-xs text-red-700">
              {error}
            </p>
          )}

          <div className="sm:col-span-2">
            <button
              type="submit"
              disabled={loading}
              className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
            >
              {loading ? "Creating..." : "Create Organisation"}
            </button>
          </div>
        </form>
      ) : (
        <form
          onSubmit={handleGoAcceptInvite}
          className="space-y-4 rounded-lg border border-slate-200 bg-white p-6"
        >
          <div>
            <label className="block text-xs font-medium text-slate-700">
              Invitation Token
            </label>
            <input
              type="text"
              required
              value={inviteToken}
              onChange={(e) => setInviteToken(e.target.value)}
              placeholder="Paste the invitation token you received"
              className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
          {error && (
            <p className="rounded-md bg-red-50 px-3 py-2 text-xs text-red-700">
              {error}
            </p>
          )}
          <button
            type="submit"
            className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
          >
            Continue to Accept Invitation
          </button>
        </form>
      )}
    </div>
  );
}

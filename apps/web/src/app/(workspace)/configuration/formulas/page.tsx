"use client";

import { useCallback, useEffect, useState } from "react";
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

interface FormulaDef {
  id: string;
  formula_key: string;
  name: string;
  category: string;
  input_variables: string[];
  output_unit: string;
  expression: string;
  version_number: number;
  status: string;
}

const AVAILABLE_VARS = [
  "product_cost",
  "freight",
  "insurance",
  "customs_duty",
  "other_costs",
];

export default function FormulaLibraryPage() {
  const { activeOrgId } = useActiveOrg();
  const [formulas, setFormulas] = useState<FormulaDef[]>([]);
  const [formulaKey, setFormulaKey] = useState("landed_cost_std");
  const [name, setName] = useState("Standard Landed Cost");
  const [category, setCategory] = useState("LANDED_COST");
  const [expression, setExpression] = useState(
    "product_cost + freight + insurance + customs_duty + other_costs"
  );
  const [testInputs, setTestInputs] = useState<Record<string, string>>({
    product_cost: "1000",
    freight: "100",
    insurance: "20",
    customs_duty: "50",
    other_costs: "30",
  });
  const [testResult, setTestResult] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const loadFormulas = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const rows = await apiFetch<FormulaDef[]>(
        `/v1/organisations/${activeOrgId}/formulas`,
        { accessToken: token }
      );
      setFormulas(rows);
    } catch {
      // ignore initial empty state
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadFormulas();
  }, [loadFormulas]);

  async function handleSaveDraft(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/formulas`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          formula_key: formulaKey,
          name,
          category,
          input_variables: AVAILABLE_VARS,
          output_unit: "EUR",
          expression,
        }),
      });
      await loadFormulas();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save formula");
    }
  }

  async function handleTestFormula(id: string) {
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      const numericInputs: Record<string, number> = {};
      for (const v of AVAILABLE_VARS) {
        numericInputs[v] = Number(testInputs[v] ?? 0);
      }
      const res = await apiFetch<{
        result: number;
        output_unit: string;
        published_comparison: number | null;
      }>(`/v1/organisations/${activeOrgId}/formulas/${id}/test`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({ inputs: numericInputs }),
      });
      setTestResult(
        `Calculated Output: ${res.result} ${res.output_unit}` +
          (res.published_comparison !== null
            ? ` (Published version: ${res.published_comparison} ${res.output_unit})`
            : "")
      );
    } catch (err) {
      setError(err instanceof Error ? err.message : "Formula test failed");
    }
  }

  async function handleTransition(
    id: string,
    action: "submit-review" | "publish"
  ) {
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/formulas/${id}/${action}`,
        { method: "POST", accessToken: token }
      );
      await loadFormulas();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Action failed");
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Formula Library"
        description="Visual builder for organisation-specific landed cost, freight, margin, and pricing formulas (illustrative calculations only; never overrides official tariff law)."
      />

      {error && <Alert variant="destructive">{error}</Alert>}
      {testResult && <Alert variant="success">{testResult}</Alert>}

      <Card>
        <CardHeader>
          <CardTitle>Create Formula Draft</CardTitle>
        </CardHeader>
        <CardContent>
          <form onSubmit={handleSaveDraft} className="space-y-4">
            <div className="grid gap-3 sm:grid-cols-3">
              <Input
                required
                placeholder="Formula key"
                value={formulaKey}
                onChange={(e) => setFormulaKey(e.target.value)}
              />
              <Input
                required
                placeholder="Formula name"
                value={name}
                onChange={(e) => setName(e.target.value)}
              />
              <Select
                value={category}
                onChange={(e) => setCategory(e.target.value)}
              >
                <option value="LANDED_COST">Landed Cost</option>
                <option value="FREIGHT_ALLOCATION">Freight Allocation</option>
                <option value="INSURANCE_ALLOCATION">Insurance Allocation</option>
                <option value="BUYER_MARGIN">Buyer Margin</option>
                <option value="ORG_PRICING">Organisation Pricing</option>
              </Select>
            </div>

            <div className="flex flex-wrap gap-1.5">
              {AVAILABLE_VARS.map((v) => (
                <Button
                  key={v}
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={() => setExpression((prev) => `${prev} + ${v}`)}
                >
                  + {v}
                </Button>
              ))}
            </div>

            <Input
              required
              value={expression}
              onChange={(e) => setExpression(e.target.value)}
              className="font-mono text-xs"
            />

            <div className="grid gap-2 sm:grid-cols-5">
              {AVAILABLE_VARS.map((v) => (
                <div key={v} className="space-y-1">
                  <label className="block text-[11px] text-[var(--muted-foreground)]">
                    {v} (EUR)
                  </label>
                  <Input
                    type="number"
                    value={testInputs[v] ?? "0"}
                    onChange={(e) =>
                      setTestInputs((prev) => ({ ...prev, [v]: e.target.value }))
                    }
                  />
                </div>
              ))}
            </div>

            <Button type="submit">Save New Draft Version</Button>
          </form>
        </CardContent>
      </Card>

      {formulas.length === 0 ? (
        <EmptyState
          title="No custom formulas yet"
          description="Save a formula draft above to test and publish versioned organisation calculations."
        />
      ) : (
        <Card>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Name</TableHead>
                <TableHead>Expression</TableHead>
                <TableHead>Version</TableHead>
                <TableHead>Status</TableHead>
                <TableHead className="text-right">Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {formulas.map((f) => (
                <TableRow key={f.id}>
                  <TableCell className="font-medium">
                    {f.name}
                    <div className="text-[11px] text-[var(--muted-foreground)]">
                      {f.category}
                    </div>
                  </TableCell>
                  <TableCell className="font-mono text-xs">
                    {f.expression}
                  </TableCell>
                  <TableCell className="tabular-nums">
                    v{f.version_number}
                  </TableCell>
                  <TableCell>
                    <StatusBadge status={f.status} />
                  </TableCell>
                  <TableCell className="space-x-2 text-right">
                    <Button
                      size="sm"
                      variant="outline"
                      onClick={() => handleTestFormula(f.id)}
                    >
                      Test
                    </Button>
                    {f.status === "DRAFT" && (
                      <Button
                        size="sm"
                        variant="outline"
                        onClick={() => handleTransition(f.id, "submit-review")}
                      >
                        Submit Review
                      </Button>
                    )}
                    {(f.status === "DRAFT" || f.status === "IN_REVIEW") && (
                      <Button
                        size="sm"
                        onClick={() => handleTransition(f.id, "publish")}
                      >
                        Publish
                      </Button>
                    )}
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

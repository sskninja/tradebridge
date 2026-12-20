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

interface BusinessRule {
  id: string;
  rule_key: string;
  name: string;
  category: string;
  trigger_event: string;
  condition_field: string;
  condition_operator: string;
  condition_value: string;
  action_type: string;
  enabled: boolean;
  version_number: number;
}

export default function BusinessRulesPage() {
  const { activeOrgId } = useActiveOrg();
  const [rules, setRules] = useState<BusinessRule[]>([]);
  const [ruleKey, setRuleKey] = useState("quote_approval_limit");
  const [name, setName] = useState("Require manager approval above 10,000 EUR");
  const [category, setCategory] = useState("APPROVAL_THRESHOLD");
  const [field, setField] = useState("quotation_total_cost");
  const [operator, setOperator] = useState("GT");
  const [value, setValue] = useState("10000");
  const [action, setAction] = useState("REQUIRE_MANAGER_APPROVAL");
  const [sampleCost, setSampleCost] = useState("15000");
  const [testOutcome, setTestOutcome] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const loadRules = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const rows = await apiFetch<BusinessRule[]>(
        `/v1/organisations/${activeOrgId}/business-rules`,
        { accessToken: token }
      );
      setRules(rows);
    } catch {
      // ignore
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadRules();
  }, [loadRules]);

  async function handleCreate(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/business-rules`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          rule_key: ruleKey,
          name,
          category,
          trigger_event: "QUOTATION_SUBMITTED",
          condition_field: field,
          condition_operator: operator,
          condition_value: value,
          action_type: action,
        }),
      });
      await loadRules();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save rule");
    }
  }

  async function handleTest(ruleId: string) {
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      const res = await apiFetch<{ matched: boolean; action_type: string }>(
        `/v1/organisations/${activeOrgId}/business-rules/${ruleId}/test`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            sample_record: { [field]: Number(sampleCost) },
          }),
        }
      );
      setTestOutcome(
        res.matched
          ? `Rule MATCHED → Action: ${res.action_type}`
          : "Rule did NOT match sample record."
      );
    } catch (err) {
      setError(err instanceof Error ? err.message : "Rule test failed");
    }
  }

  async function handleToggle(ruleId: string) {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/business-rules/${ruleId}/toggle`,
      { method: "POST", accessToken: token }
    );
    await loadRules();
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Business Rules"
        description="Organisation-specific operational policies (approval thresholds, lead-time alerts, document gates)—distinct from official legal trade rules."
      />

      {error && <Alert variant="destructive">{error}</Alert>}
      {testOutcome && <Alert variant="success">{testOutcome}</Alert>}

      <Card>
        <CardHeader>
          <CardTitle>Structured Rule Builder (WHEN → THEN)</CardTitle>
        </CardHeader>
        <CardContent>
          <form onSubmit={handleCreate} className="space-y-3">
            <div className="grid gap-3 sm:grid-cols-3">
              <Input
                required
                placeholder="Rule key"
                value={ruleKey}
                onChange={(e) => setRuleKey(e.target.value)}
              />
              <Input
                required
                placeholder="Rule name"
                value={name}
                onChange={(e) => setName(e.target.value)}
              />
              <Select
                value={category}
                onChange={(e) => setCategory(e.target.value)}
              >
                <option value="APPROVAL_THRESHOLD">Approval Threshold</option>
                <option value="LEAD_TIME_FLAG">Lead Time Flag</option>
                <option value="DOCUMENT_GATE">Document Gate</option>
                <option value="LANDED_COST_TARGET">Landed Cost Target</option>
              </Select>
            </div>

            <div className="grid gap-3 sm:grid-cols-4">
              <Input
                required
                placeholder="Field (e.g. quotation_total_cost)"
                value={field}
                onChange={(e) => setField(e.target.value)}
              />
              <Select
                value={operator}
                onChange={(e) => setOperator(e.target.value)}
              >
                <option value="GT">&gt; (Greater than)</option>
                <option value="GTE">&gt;= (At least)</option>
                <option value="LT">&lt; (Less than)</option>
                <option value="EQ">= (Equals)</option>
              </Select>
              <Input
                required
                placeholder="Threshold value"
                value={value}
                onChange={(e) => setValue(e.target.value)}
              />
              <Input
                required
                placeholder="Action"
                value={action}
                onChange={(e) => setAction(e.target.value)}
              />
            </div>

            <div className="flex flex-wrap items-center gap-3">
              <Input
                type="number"
                value={sampleCost}
                onChange={(e) => setSampleCost(e.target.value)}
                className="w-40"
                placeholder="Sample value"
              />
              <Button type="submit">Save Business Rule</Button>
            </div>
          </form>
        </CardContent>
      </Card>

      {rules.length === 0 ? (
        <EmptyState
          title="No business rules configured"
          description="Create your first approval threshold or operational alert rule above."
        />
      ) : (
        <Card>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Rule</TableHead>
                <TableHead>Condition</TableHead>
                <TableHead>Action</TableHead>
                <TableHead>Status</TableHead>
                <TableHead className="text-right">Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {rules.map((r) => (
                <TableRow key={r.id}>
                  <TableCell className="font-medium">{r.name}</TableCell>
                  <TableCell className="font-mono text-xs">
                    {r.condition_field} {r.condition_operator} {r.condition_value}
                  </TableCell>
                  <TableCell className="text-xs">{r.action_type}</TableCell>
                  <TableCell>
                    <StatusBadge status={r.enabled ? "PUBLISHED" : "ARCHIVED"} />
                  </TableCell>
                  <TableCell className="space-x-2 text-right">
                    <Button
                      size="sm"
                      variant="outline"
                      onClick={() => handleTest(r.id)}
                    >
                      Test Sample
                    </Button>
                    <Button
                      size="sm"
                      variant="outline"
                      onClick={() => handleToggle(r.id)}
                    >
                      {r.enabled ? "Disable" : "Enable"}
                    </Button>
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

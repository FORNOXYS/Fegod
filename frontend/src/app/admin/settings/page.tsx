"use client";

import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Modal } from "@/components/admin/modal";
import { PageHeader } from "@/components/admin/page-header";
import {
  DataTable,
  EmptyState,
  TBody,
  TableHead,
  Td,
  Th,
  Tr,
} from "@/components/admin/table";
import {
  ErrorBanner,
  extractError,
  Field,
} from "@/components/admin/form";
import { JsonTextarea } from "@/components/admin/json-textarea";
import {
  useCreateSettingMutation,
  useDeleteSettingMutation,
  useListSettingsQuery,
  usePatchSettingMutation,
} from "@/services/endpoints/admin-endpoints";

export default function SettingsPage() {
  const { data: settings = [], isLoading } = useListSettingsQuery();
  const [editing, setEditing] = useState<AdminSetting | null>(null);
  const [creating, setCreating] = useState(false);

  return (
    <div>
      <PageHeader
        title="Settings"
        description="Key/JSON-value system settings. Anything that's not a feature flag belongs here."
        action={
          <Button size="sm" onClick={() => setCreating(true)}>
            <Plus size={12} />
            New setting
          </Button>
        }
      />

      {isLoading ? (
        <EmptyState message="Loading settings..." />
      ) : settings.length === 0 ? (
        <EmptyState message="No settings yet — create one." />
      ) : (
        <DataTable>
          <TableHead>
            <Th>Key</Th>
            <Th>Value</Th>
            <Th className="w-32">Updated</Th>
          </TableHead>
          <TBody>
            {settings.map((s) => (
              <Tr key={s.id} onClick={() => setEditing(s)}>
                <Td>
                  <span className="font-mono text-[0.8rem] text-text1">
                    {s.key}
                  </span>
                  {s.description && (
                    <div className="text-[0.7rem] text-text3 mt-0.5">
                      {s.description}
                    </div>
                  )}
                </Td>
                <Td className="font-mono text-[0.75rem] text-text2 max-w-md truncate">
                  {previewJson(s.value)}
                </Td>
                <Td className="font-mono text-[0.7rem] text-text3">
                  {new Date(s.updated_at).toLocaleString()}
                </Td>
              </Tr>
            ))}
          </TBody>
        </DataTable>
      )}

      {editing && (
        <EditSettingDialog
          setting={editing}
          onClose={() => setEditing(null)}
        />
      )}
      {creating && (
        <CreateSettingDialog onClose={() => setCreating(false)} />
      )}
    </div>
  );
}

function EditSettingDialog({
  setting,
  onClose,
}: {
  setting: AdminSetting;
  onClose: () => void;
}) {
  const [valueText, setValueText] = useState(
    JSON.stringify(setting.value, null, 2),
  );
  const [description, setDescription] = useState(setting.description ?? "");
  const [error, setError] = useState<string | null>(null);
  const [patch, patchState] = usePatchSettingMutation();
  const [del, delState] = useDeleteSettingMutation();

  async function save() {
    setError(null);
    let value: JsonValue;
    try {
      value = JSON.parse(valueText) as JsonValue;
    } catch {
      setError("value must be valid JSON");
      return;
    }
    try {
      await patch({
        id: setting.id,
        body: {
          value,
          description: description.trim() === "" ? null : description,
        },
      }).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  async function handleDelete() {
    if (!confirm(`Delete setting "${setting.key}"?`)) return;
    setError(null);
    try {
      await del(setting.id).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  return (
    <Modal
      open
      onClose={onClose}
      title={setting.key}
      description="Edit setting"
      width="lg"
      footer={
        <>
          <Button
            variant="destructive"
            size="sm"
            onClick={handleDelete}
            disabled={patchState.isLoading || delState.isLoading}
          >
            <Trash2 size={11} />
            Delete
          </Button>
          <div className="flex-1" />
          <Button variant="elevated" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button size="sm" onClick={save} disabled={patchState.isLoading}>
            {patchState.isLoading ? "..." : "Save"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <ErrorBanner message={error} />
        <Field label="Value (JSON)">
          <JsonTextarea value={valueText} onChange={setValueText} />
        </Field>
        <Field label="Description">
          <Input
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
        </Field>
      </div>
    </Modal>
  );
}

function CreateSettingDialog({ onClose }: { onClose: () => void }) {
  const [key, setKey] = useState("");
  const [valueText, setValueText] = useState("null");
  const [description, setDescription] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [create, createState] = useCreateSettingMutation();

  async function save() {
    setError(null);
    let value: JsonValue;
    try {
      value = JSON.parse(valueText) as JsonValue;
    } catch {
      setError("value must be valid JSON");
      return;
    }
    try {
      await create({
        key,
        value,
        description: description.trim() === "" ? null : description,
      }).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  return (
    <Modal
      open
      onClose={onClose}
      title="New setting"
      width="lg"
      footer={
        <>
          <Button variant="elevated" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button size="sm" onClick={save} disabled={createState.isLoading}>
            {createState.isLoading ? "..." : "Create"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <ErrorBanner message={error} />
        <Field label="Key">
          <Input value={key} onChange={(e) => setKey(e.target.value)} />
        </Field>
        <Field
          label="Value (JSON)"
          hint='Any JSON value: "string", 42, true, null, {...}, [...]'
        >
          <JsonTextarea value={valueText} onChange={setValueText} />
        </Field>
        <Field label="Description">
          <Input
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
        </Field>
      </div>
    </Modal>
  );
}

function previewJson(v: JsonValue): string {
  if (typeof v === "string") return JSON.stringify(v);
  if (typeof v === "number" || typeof v === "boolean" || v === null)
    return String(v);
  return JSON.stringify(v);
}

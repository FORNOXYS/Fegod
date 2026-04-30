"use client";

import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { Badge } from "@/components/ui/badge";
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
  ToggleRow,
} from "@/components/admin/form";
import { JsonTextarea } from "@/components/admin/json-textarea";
import {
  useCreateFlagMutation,
  useDeleteFlagMutation,
  useListFlagsQuery,
  usePatchFlagMutation,
} from "@/services/endpoints/admin-endpoints";

export default function FlagsPage() {
  const { data: flags = [], isLoading } = useListFlagsQuery();
  const [editing, setEditing] = useState<AdminFlag | null>(null);
  const [creating, setCreating] = useState(false);

  return (
    <div>
      <PageHeader
        title="Feature flags"
        description="Toggle behavior on and off without redeploying. Optionally attach a JSON payload."
        action={
          <Button size="sm" onClick={() => setCreating(true)}>
            <Plus size={12} />
            New flag
          </Button>
        }
      />

      {isLoading ? (
        <EmptyState message="Loading flags..." />
      ) : flags.length === 0 ? (
        <EmptyState message="No flags yet — create one." />
      ) : (
        <DataTable>
          <TableHead>
            <Th>Key</Th>
            <Th>Description</Th>
            <Th className="w-24">State</Th>
            <Th className="w-32">Updated</Th>
          </TableHead>
          <TBody>
            {flags.map((f) => (
              <Tr key={f.id} onClick={() => setEditing(f)}>
                <Td>
                  <span className="font-mono text-[0.8rem] text-text1">
                    {f.key}
                  </span>
                </Td>
                <Td className="text-text2 text-[0.78rem]">
                  {f.description ?? "—"}
                </Td>
                <Td>
                  {f.enabled ? (
                    <Badge variant="playing">on</Badge>
                  ) : (
                    <Badge variant="idle">off</Badge>
                  )}
                </Td>
                <Td className="font-mono text-[0.7rem] text-text3">
                  {new Date(f.updated_at).toLocaleString()}
                </Td>
              </Tr>
            ))}
          </TBody>
        </DataTable>
      )}

      {editing && (
        <EditFlagDialog flag={editing} onClose={() => setEditing(null)} />
      )}
      {creating && <CreateFlagDialog onClose={() => setCreating(false)} />}
    </div>
  );
}

function EditFlagDialog({
  flag,
  onClose,
}: {
  flag: AdminFlag;
  onClose: () => void;
}) {
  const [enabled, setEnabled] = useState(flag.enabled);
  const [description, setDescription] = useState(flag.description ?? "");
  const [payloadText, setPayloadText] = useState(
    flag.payload === null ? "" : JSON.stringify(flag.payload, null, 2),
  );
  const [error, setError] = useState<string | null>(null);
  const [patch, patchState] = usePatchFlagMutation();
  const [del, delState] = useDeleteFlagMutation();

  async function save() {
    setError(null);
    let payload: JsonValue | null = null;
    if (payloadText.trim() !== "") {
      try {
        payload = JSON.parse(payloadText) as JsonValue;
      } catch {
        setError("payload must be valid JSON or empty");
        return;
      }
    }
    try {
      await patch({
        id: flag.id,
        body: {
          enabled,
          description: description.trim() === "" ? null : description,
          payload,
        },
      }).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  async function handleDelete() {
    if (!confirm(`Delete flag "${flag.key}"?`)) return;
    setError(null);
    try {
      await del(flag.id).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  return (
    <Modal
      open
      onClose={onClose}
      title={flag.key}
      description="Edit feature flag"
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
        <ToggleRow
          label="Enabled"
          checked={enabled}
          onChange={setEnabled}
          description="When off, the flag's behavior is gated."
        />
        <Field label="Description">
          <Input
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
        </Field>
        <Field label="Payload (JSON)" hint="Leave empty for no payload.">
          <JsonTextarea value={payloadText} onChange={setPayloadText} />
        </Field>
      </div>
    </Modal>
  );
}

function CreateFlagDialog({ onClose }: { onClose: () => void }) {
  const [key, setKey] = useState("");
  const [description, setDescription] = useState("");
  const [enabled, setEnabled] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [create, createState] = useCreateFlagMutation();

  async function save() {
    setError(null);
    try {
      await create({
        key,
        enabled,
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
      title="New feature flag"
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
        <Field
          label="Key"
          hint="Conventionally dot-separated, e.g. music.shuffle_v2"
        >
          <Input value={key} onChange={(e) => setKey(e.target.value)} />
        </Field>
        <Field label="Description">
          <Input
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
        </Field>
        <ToggleRow
          label="Enabled"
          checked={enabled}
          onChange={setEnabled}
        />
      </div>
    </Modal>
  );
}


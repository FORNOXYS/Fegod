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
import {
  useCreateRoleMutation,
  useDeleteRoleMutation,
  useListPermissionsQuery,
  useListRolesQuery,
  usePatchRoleMutation,
  useSetRolePermissionsMutation,
} from "@/services/endpoints/admin-endpoints";

export default function RolesPage() {
  const { data: roles = [], isLoading } = useListRolesQuery();
  const { data: permissions = [] } = useListPermissionsQuery();
  const [editing, setEditing] = useState<AdminRole | null>(null);
  const [creating, setCreating] = useState(false);

  return (
    <div>
      <PageHeader
        title="Roles"
        description="Group permissions and assign roles to users."
        action={
          <Button size="sm" onClick={() => setCreating(true)}>
            <Plus size={12} />
            New role
          </Button>
        }
      />

      {isLoading ? (
        <EmptyState message="Loading roles..." />
      ) : roles.length === 0 ? (
        <EmptyState message="No roles yet — create one to get started." />
      ) : (
        <DataTable>
          <TableHead>
            <Th>Name</Th>
            <Th>Description</Th>
            <Th className="w-32">Permissions</Th>
          </TableHead>
          <TBody>
            {roles.map((r) => (
              <Tr key={r.id} onClick={() => setEditing(r)}>
                <Td>
                  <span className="font-syne font-bold text-text1">
                    {r.name}
                  </span>
                </Td>
                <Td className="text-text2 text-[0.78rem]">
                  {r.description ?? "—"}
                </Td>
                <Td className="font-mono text-[0.78rem] text-text2">
                  {r.permission_ids.length}
                </Td>
              </Tr>
            ))}
          </TBody>
        </DataTable>
      )}

      {editing && (
        <EditRoleDialog
          role={editing}
          permissions={permissions}
          onClose={() => setEditing(null)}
        />
      )}
      {creating && (
        <CreateRoleDialog onClose={() => setCreating(false)} />
      )}
    </div>
  );
}

function EditRoleDialog({
  role,
  permissions,
  onClose,
}: {
  role: AdminRole;
  permissions: AdminPermission[];
  onClose: () => void;
}) {
  const [name, setName] = useState(role.name);
  const [description, setDescription] = useState(role.description ?? "");
  const [permissionIds, setPermissionIds] = useState<number[]>(
    role.permission_ids,
  );
  const [error, setError] = useState<string | null>(null);
  const [patch, patchState] = usePatchRoleMutation();
  const [setPerms, setPermsState] = useSetRolePermissionsMutation();
  const [del, delState] = useDeleteRoleMutation();
  const saving = patchState.isLoading || setPermsState.isLoading;

  function togglePerm(id: number) {
    setPermissionIds((current) =>
      current.includes(id)
        ? current.filter((p) => p !== id)
        : [...current, id],
    );
  }

  async function save() {
    setError(null);
    try {
      await patch({
        id: role.id,
        body: {
          name,
          description: description.trim() === "" ? null : description,
        },
      }).unwrap();
      await setPerms({ id: role.id, permission_ids: permissionIds }).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  async function handleDelete() {
    if (!confirm(`Delete role "${role.name}"?`)) return;
    setError(null);
    try {
      await del(role.id).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  return (
    <Modal
      open
      onClose={onClose}
      title={`Edit role: ${role.name}`}
      width="lg"
      footer={
        <>
          <Button
            variant="destructive"
            size="sm"
            onClick={handleDelete}
            disabled={saving || delState.isLoading || role.name === "admin"}
          >
            <Trash2 size={11} />
            Delete
          </Button>
          <div className="flex-1" />
          <Button
            variant="elevated"
            size="sm"
            onClick={onClose}
            disabled={saving}
          >
            Cancel
          </Button>
          <Button size="sm" onClick={save} disabled={saving}>
            {saving ? "..." : "Save"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <ErrorBanner message={error} />
        <Field label="Name">
          <Input value={name} onChange={(e) => setName(e.target.value)} />
        </Field>
        <Field label="Description">
          <Input
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
        </Field>
        <div>
          <div className="text-[0.78rem] font-syne font-bold text-text1 mb-2">
            Permissions
          </div>
          <div className="grid grid-cols-2 gap-1 max-[640px]:grid-cols-1">
            {permissions.map((p) => (
              <label
                key={p.id}
                className="flex items-start gap-2.5 px-3 py-2 rounded-[8px] hover:bg-elevated cursor-pointer"
              >
                <input
                  type="checkbox"
                  checked={permissionIds.includes(p.id)}
                  onChange={() => togglePerm(p.id)}
                  className="accent-accent mt-0.5"
                />
                <div className="min-w-0">
                  <div className="font-mono text-[0.75rem] text-text1">
                    {p.codename}
                  </div>
                  {p.description && (
                    <div className="text-[0.7rem] text-text3 truncate">
                      {p.description}
                    </div>
                  )}
                </div>
              </label>
            ))}
          </div>
        </div>
      </div>
    </Modal>
  );
}

function CreateRoleDialog({ onClose }: { onClose: () => void }) {
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [create, createState] = useCreateRoleMutation();

  async function save() {
    setError(null);
    try {
      await create({
        name,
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
      title="New role"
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
        <Field label="Name">
          <Input value={name} onChange={(e) => setName(e.target.value)} />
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

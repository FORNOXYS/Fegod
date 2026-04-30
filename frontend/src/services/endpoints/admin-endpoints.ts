import { api } from "../api";

export const adminEndpoints = api.injectEndpoints({
  endpoints: (build) => ({
    // ── Users ─────────────────────────────────────────────────────
    listUsers: build.query<AdminUser[], void>({
      query: () => "/admin/users",
      providesTags: ["Users"],
    }),
    createUser: build.mutation<AdminUser, AdminUserCreate>({
      query: (body) => ({
        url: "/admin/users",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Users"],
    }),
    patchUser: build.mutation<
      AdminUser,
      { id: number; body: AdminUserPatch }
    >({
      query: ({ id, body }) => ({
        url: `/admin/users/${id}`,
        method: "PATCH",
        body,
      }),
      invalidatesTags: ["Users"],
    }),
    deleteUser: build.mutation<void, number>({
      query: (id) => ({ url: `/admin/users/${id}`, method: "DELETE" }),
      invalidatesTags: ["Users"],
    }),
    setUserRoles: build.mutation<
      AdminUser,
      { id: number; role_ids: number[] }
    >({
      query: ({ id, role_ids }) => ({
        url: `/admin/users/${id}/roles`,
        method: "PUT",
        body: { role_ids },
      }),
      invalidatesTags: ["Users"],
    }),

    // ── Roles ─────────────────────────────────────────────────────
    listRoles: build.query<AdminRole[], void>({
      query: () => "/admin/roles",
      providesTags: ["Roles"],
    }),
    createRole: build.mutation<AdminRole, AdminRoleCreate>({
      query: (body) => ({
        url: "/admin/roles",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Roles"],
    }),
    patchRole: build.mutation<
      AdminRole,
      { id: number; body: AdminRolePatch }
    >({
      query: ({ id, body }) => ({
        url: `/admin/roles/${id}`,
        method: "PATCH",
        body,
      }),
      invalidatesTags: ["Roles"],
    }),
    deleteRole: build.mutation<void, number>({
      query: (id) => ({ url: `/admin/roles/${id}`, method: "DELETE" }),
      invalidatesTags: ["Roles"],
    }),
    setRolePermissions: build.mutation<
      AdminRole,
      { id: number; permission_ids: number[] }
    >({
      query: ({ id, permission_ids }) => ({
        url: `/admin/roles/${id}/permissions`,
        method: "PUT",
        body: { permission_ids },
      }),
      invalidatesTags: ["Roles"],
    }),

    // ── Permissions ───────────────────────────────────────────────
    listPermissions: build.query<AdminPermission[], void>({
      query: () => "/admin/permissions",
      providesTags: ["Permissions"],
    }),

    // ── Flags ─────────────────────────────────────────────────────
    listFlags: build.query<AdminFlag[], void>({
      query: () => "/admin/flags",
      providesTags: ["Flags"],
    }),
    createFlag: build.mutation<AdminFlag, AdminFlagCreate>({
      query: (body) => ({
        url: "/admin/flags",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Flags"],
    }),
    patchFlag: build.mutation<
      AdminFlag,
      { id: number; body: AdminFlagPatch }
    >({
      query: ({ id, body }) => ({
        url: `/admin/flags/${id}`,
        method: "PATCH",
        body,
      }),
      invalidatesTags: ["Flags"],
    }),
    deleteFlag: build.mutation<void, number>({
      query: (id) => ({ url: `/admin/flags/${id}`, method: "DELETE" }),
      invalidatesTags: ["Flags"],
    }),

    // ── Settings ──────────────────────────────────────────────────
    listSettings: build.query<AdminSetting[], void>({
      query: () => "/admin/settings",
      providesTags: ["Settings"],
    }),
    createSetting: build.mutation<AdminSetting, AdminSettingCreate>({
      query: (body) => ({
        url: "/admin/settings",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Settings"],
    }),
    patchSetting: build.mutation<
      AdminSetting,
      { id: number; body: AdminSettingPatch }
    >({
      query: ({ id, body }) => ({
        url: `/admin/settings/${id}`,
        method: "PATCH",
        body,
      }),
      invalidatesTags: ["Settings"],
    }),
    deleteSetting: build.mutation<void, number>({
      query: (id) => ({ url: `/admin/settings/${id}`, method: "DELETE" }),
      invalidatesTags: ["Settings"],
    }),

    // ── Audit ─────────────────────────────────────────────────────
    listAudit: build.query<AdminAuditEntry[], AdminAuditQuery | void>({
      query: (params) => ({
        url: "/admin/audit",
        params: params ?? undefined,
      }),
      providesTags: ["Audit"],
    }),
  }),
});

export const {
  useListUsersQuery,
  useCreateUserMutation,
  usePatchUserMutation,
  useDeleteUserMutation,
  useSetUserRolesMutation,
  useListRolesQuery,
  useCreateRoleMutation,
  usePatchRoleMutation,
  useDeleteRoleMutation,
  useSetRolePermissionsMutation,
  useListPermissionsQuery,
  useListFlagsQuery,
  useCreateFlagMutation,
  usePatchFlagMutation,
  useDeleteFlagMutation,
  useListSettingsQuery,
  useCreateSettingMutation,
  usePatchSettingMutation,
  useDeleteSettingMutation,
  useListAuditQuery,
} = adminEndpoints;

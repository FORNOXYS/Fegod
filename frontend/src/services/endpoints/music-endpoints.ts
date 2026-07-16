import { api } from "../api";
import type { NowPlayingData, MusicAction } from "@/types/api";

export const musicEndpoints = api.injectEndpoints({
  endpoints: (build) => ({
    getNowPlaying: build.query<NowPlayingData, string>({
      query: (guildId) => `/music/${guildId}/now-playing`,
      providesTags: (_res, _err, guildId) => [
        { type: "NowPlaying", id: guildId },
      ],
    }),
    musicAction: build.mutation<
      unknown,
      { guildId: string; action: MusicAction }
    >({
      query: ({ guildId, action }) => ({
        url: `/music/${guildId}/${action}`,
        method: "POST",
      }),
      invalidatesTags: (_res, _err, { guildId }) => [
        { type: "NowPlaying", id: guildId },
      ],
    }),
  }),
});

export const { useGetNowPlayingQuery, useMusicActionMutation } = musicEndpoints;

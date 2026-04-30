type LoopMode = "off" | "track" | "queue";

interface TrackInfo {
  title: string;
  author: string;
  uri: string | null;
  length_ms: number;
  position_ms: number;
  length_fmt: string;
  position_fmt: string;
  is_stream: boolean;
}

interface NowPlayingData {
  playing: boolean;
  paused: boolean;
  loop_mode: LoopMode;
  track: TrackInfo | null;
}

type MusicAction = "pause" | "skip" | "stop" | "loop";

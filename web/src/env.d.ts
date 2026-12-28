import type { BetongoldDebugApi } from "./types.js";

export interface GpuDeviceLostInfoLike {
  readonly message: string;
  readonly reason?: string;
}

export interface GpuDeviceLike {
  readonly lost: Promise<GpuDeviceLostInfoLike>;
  destroy(): void;
}

export interface GpuAdapterLike {
  requestDevice(): Promise<GpuDeviceLike | null>;
}

export interface NavigatorGpuLike {
  requestAdapter(options?: {
    readonly powerPreference?: "high-performance" | "low-power";
  }): Promise<GpuAdapterLike | null>;
}

declare global {
  interface Navigator {
    readonly gpu?: NavigatorGpuLike;
  }

  interface Window {
    __BETONGOLD__?: BetongoldDebugApi;
    __BG_SYNC_OVERLAYS__?: (json: string) => void;
  }
}

import type { BetongoldDebugApi } from "./types.js";

export interface GpuFeatureSetLike {
  has(name: string): boolean;
}

export interface GpuDeviceLike {
  destroy(): void;
}

export interface GpuAdapterLike {
  readonly features?: GpuFeatureSetLike;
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

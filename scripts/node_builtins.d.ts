// Minimal strict Node 24 built-in declarations for `scripts/*.ts`
// (zero `@types/node` dependency and zero `any`).

declare module "node:fs" {
  export interface Stats {
    isFile(): boolean;
    isDirectory(): boolean;
    isSymbolicLink(): boolean;
    readonly size: number;
  }

  export interface Dirent {
    readonly name: string;
    isFile(): boolean;
    isDirectory(): boolean;
    isSymbolicLink(): boolean;
  }

  export interface ReadStreamLike {
    pipe<T>(dest: T): T;
    on(event: "error", listener: (err: Error) => void): this;
  }

  export function existsSync(path: string): boolean;
  export function statSync(path: string): Stats;
  export function lstatSync(path: string): Stats;
  export function readFileSync(path: string): NodeBuffer;
  export function readFileSync(path: string, encoding: "utf8"): string;
  export function writeFileSync(path: string, data: string | Uint8Array): void;
  export function mkdirSync(path: string, options?: { readonly recursive?: boolean }): void;
  export function rmSync(
    path: string,
    options?: { readonly recursive?: boolean; readonly force?: boolean },
  ): void;
  export function renameSync(oldPath: string, newPath: string): void;
  export function unlinkSync(path: string): void;
  export function copyFileSync(src: string, dest: string): void;
  export function cpSync(
    src: string,
    dest: string,
    options?: { readonly recursive?: boolean; readonly force?: boolean },
  ): void;
  export function readdirSync(
    path: string,
    options: { readonly withFileTypes: true },
  ): readonly Dirent[];
  export function readdirSync(path: string): readonly string[];
  export function mkdtempSync(prefix: string): string;
  export function createReadStream(
    path: string,
    options?: { readonly start?: number; readonly end?: number },
  ): ReadStreamLike;
}

declare module "node:path" {
  export function resolve(...paths: readonly string[]): string;
  export function join(...paths: readonly string[]): string;
  export function dirname(path: string): string;
  export function basename(path: string): string;
  export function extname(path: string): string;
  export function relative(from: string, to: string): string;
  export const sep: string;
}

declare module "node:os" {
  export function homedir(): string;
  export function hostname(): string;
  export function tmpdir(): string;
}

declare module "node:crypto" {
  export interface Hash {
    update(data: string | Uint8Array): this;
    digest(encoding: "hex"): string;
  }
  export function createHash(algorithm: "sha256"): Hash;
}

declare module "node:child_process" {
  export interface ReadableLike {
    on(event: "data", listener: (chunk: Uint8Array | string) => void): this;
    setEncoding?(encoding: "utf8"): void;
  }

  export interface ChildProcess {
    readonly pid?: number | undefined;
    readonly stdout: ReadableLike | null;
    readonly stderr: ReadableLike | null;
    readonly exitCode: number | null;
    kill(signal?: string): boolean;
    on(event: "exit", listener: (code: number | null, signal: string | null) => void): this;
    on(event: "error", listener: (err: Error) => void): this;
  }

  export interface SpawnOptions {
    readonly cwd?: string;
    readonly env?: Readonly<Record<string, string | undefined>>;
    readonly stdio?: "inherit" | "pipe" | readonly ("ignore" | "pipe" | "inherit")[];
  }

  export interface SpawnSyncResult {
    readonly status: number | null;
    readonly error?: Error | undefined;
  }

  export function spawn(
    command: string,
    args?: readonly string[],
    options?: SpawnOptions,
  ): ChildProcess;

  export function spawnSync(
    command: string,
    args?: readonly string[],
    options?: SpawnOptions,
  ): SpawnSyncResult;
}

declare module "node:http" {
  export interface IncomingMessage {
    readonly method?: string | undefined;
    readonly url?: string | undefined;
    readonly headers: Readonly<Record<string, string | readonly string[] | undefined>>;
    readonly statusCode?: number | undefined;
    on(event: "data", listener: (chunk: Uint8Array | string) => void): this;
    on(event: "end", listener: () => void): this;
    on(event: "error", listener: (err: Error) => void): this;
  }

  export interface ServerResponse {
    readonly headersSent: boolean;
    writeHead(statusCode: number, headers?: Readonly<Record<string, string | number>>): this;
    end(chunk?: string | Uint8Array): this;
  }

  export interface AddressInfo {
    readonly address: string;
    readonly family: string;
    readonly port: number;
  }

  export interface Server {
    listen(port: number, hostname?: string, cb?: () => void): this;
    close(cb?: (err?: Error) => void): this;
    address(): string | AddressInfo | null;
    on(event: "error", listener: (err: Error) => void): this;
  }

  export function createServer(
    listener: (req: IncomingMessage, res: ServerResponse) => void,
  ): Server;

  export function get(
    url: string,
    cb: (res: IncomingMessage) => void,
  ): { on(event: "error", listener: (err: Error) => void): unknown };

  export function request(
    url: string,
    options: { readonly method?: string },
    cb: (res: IncomingMessage) => void,
  ): {
    on(event: "error", listener: (err: Error) => void): unknown;
    end(): void;
  };
}

declare module "node:url" {
  export function fileURLToPath(url: string): string;
}

declare module "node:zlib" {
  export function gzipSync(data: Uint8Array, options?: { readonly level?: number }): Uint8Array;
}

interface NodeBuffer extends Uint8Array {
  toString(encoding?: "utf8" | "base64" | "hex"): string;
}

interface NodeBufferCtor {
  from(input: string, encoding?: "utf8" | "base64" | "hex"): NodeBuffer;
  from(input: Uint8Array): NodeBuffer;
  concat(list: readonly Uint8Array[]): NodeBuffer;
}

interface ImportMeta {
  readonly url: string;
}

interface NodeProcess {
  readonly argv: readonly string[];
  readonly env: Readonly<Record<string, string | undefined>>;
  readonly pid: number;
  readonly execPath: string;
  exitCode?: number;
  cwd(): string;
  exit(code?: number): never;
  on(event: "SIGINT" | "SIGTERM" | "exit", listener: () => void): void;
  stdout: { write(chunk: string): boolean };
  stderr: { write(chunk: string): boolean };
}

interface CdpWebSocketMessageEvent {
  readonly data: unknown;
}

interface CdpWebSocket {
  addEventListener(type: "open" | "close", listener: () => void): void;
  addEventListener(type: "error", listener: (ev: unknown) => void): void;
  addEventListener(type: "message", listener: (ev: CdpWebSocketMessageEvent) => void): void;
  send(data: string): void;
  close(): void;
}

declare const process: NodeProcess;
declare const Buffer: NodeBufferCtor;
declare const WebAssembly: {
  validate(bytes: Uint8Array): boolean;
};
declare const WebSocket: new (url: string) => CdpWebSocket;
declare function setTimeout(cb: () => void, ms: number): unknown;
declare function clearTimeout(id: unknown): void;
declare const console: {
  log(...args: readonly unknown[]): void;
  warn(...args: readonly unknown[]): void;
  error(...args: readonly unknown[]): void;
};
declare class URL {
  public readonly pathname: string;
  public readonly search: string;
  public readonly searchParams: { has(name: string): boolean; get(name: string): string | null };
  public constructor(input: string, base?: string);
}

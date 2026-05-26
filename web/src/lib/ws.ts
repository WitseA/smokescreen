export type LobbyEvent = { type: 'roster'; players: string[] };

export interface LobbyClientHandlers {
  onEvent?(event: LobbyEvent): void;
  onOpen?(): void;
  onClose?(ev: CloseEvent): void;
  onError?(ev: Event): void;
}

export class LobbyClient {
  private socket: WebSocket | null = null;

  constructor(
    private readonly code: string,
    private readonly nickname: string,
    private readonly handlers: LobbyClientHandlers = {}
  ) {}

  connect(): void {
    const protocol = location.protocol === 'https:' ? 'wss' : 'ws';
    const url = `${protocol}://${location.host}/ws/${encodeURIComponent(this.code)}?nickname=${encodeURIComponent(this.nickname)}`;
    const ws = new WebSocket(url);
    this.socket = ws;

    ws.onopen = () => this.handlers.onOpen?.();
    ws.onerror = (e) => this.handlers.onError?.(e);
    ws.onclose = (e) => this.handlers.onClose?.(e);
    ws.onmessage = (e) => {
      try {
        const event = JSON.parse(e.data) as LobbyEvent;
        this.handlers.onEvent?.(event);
      } catch {
        /* ignore malformed */
      }
    };
  }

  send(payload: unknown): void {
    if (this.socket?.readyState === WebSocket.OPEN) {
      this.socket.send(JSON.stringify(payload));
    }
  }

  close(): void {
    this.socket?.close();
    this.socket = null;
  }
}

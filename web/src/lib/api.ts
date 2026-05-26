export type GameType = 'secret_hitler' | 'wavelength' | 'impostor';

export interface LobbyDetail {
  code: string;
  game_type: GameType;
  host_nickname: string;
  status: 'waiting' | 'in_progress' | 'finished';
  max_players: number;
  players: string[];
}

export class ApiError extends Error {
  constructor(public status: number, message: string) {
    super(message);
  }
}

async function parseError(res: Response): Promise<never> {
  let msg = res.statusText;
  try {
    const body = (await res.json()) as { error?: string };
    if (body.error) msg = body.error;
  } catch {
    /* non-JSON body */
  }
  throw new ApiError(res.status, msg);
}

export async function createLobby(
  hostNickname: string,
  gameType: GameType
): Promise<{ code: string }> {
  const res = await fetch('/api/lobby', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ host_nickname: hostNickname, game_type: gameType })
  });
  if (!res.ok) await parseError(res);
  return res.json();
}

export async function getLobby(code: string): Promise<LobbyDetail> {
  const res = await fetch(`/api/lobby/${encodeURIComponent(code)}`);
  if (!res.ok) await parseError(res);
  return res.json();
}

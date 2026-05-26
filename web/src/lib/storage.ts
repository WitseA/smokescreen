const NICK_KEY = 'smokescreen.nickname';

export function loadNickname(): string {
  if (typeof localStorage === 'undefined') return '';
  return localStorage.getItem(NICK_KEY) ?? '';
}

export function saveNickname(nickname: string): void {
  if (typeof localStorage === 'undefined') return;
  localStorage.setItem(NICK_KEY, nickname);
}

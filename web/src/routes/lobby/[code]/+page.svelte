<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { page } from '$app/stores';
  import { goto } from '$app/navigation';
  import Button from '$lib/components/Button.svelte';
  import { getLobby, type LobbyDetail } from '$lib/api';
  import { LobbyClient } from '$lib/ws';
  import { loadNickname, saveNickname } from '$lib/storage';

  let code = '';
  let nickname = loadNickname();
  let nicknameInput = nickname;
  let joined = false;
  let lobby: LobbyDetail | null = null;
  let players: string[] = [];
  let error = '';
  let client: LobbyClient | null = null;

  $: code = $page.params.code?.toUpperCase() ?? '';

  onMount(async () => {
    try {
      lobby = await getLobby(code);
      players = lobby.players;
      if (nickname) await join();
    } catch (e) {
      error = e instanceof Error ? e.message : 'Lobby not found';
    }
  });

  onDestroy(() => client?.close());

  async function join() {
    const trimmed = nicknameInput.trim();
    if (!trimmed) {
      error = 'Pick a nickname';
      return;
    }
    nickname = trimmed;
    saveNickname(nickname);
    error = '';

    client = new LobbyClient(code, nickname, {
      onEvent(event) {
        if (event.type === 'roster') players = event.players;
      },
      onClose() { joined = false; },
      onError() { error = 'Connection lost'; }
    });
    client.connect();
    joined = true;
  }

  function leave() {
    client?.close();
    client = null;
    joined = false;
    goto('/');
  }

  function gameTitle(t: string): string {
    return t.replace('_', ' ').replace(/\b\w/g, (c) => c.toUpperCase());
  }
</script>

<section class="page container">
  {#if error && !lobby}
    <div class="not-found">
      <span class="kicker">★ NO ENTRY ★</span>
      <h1 class="display title">Lobby not&nbsp;found</h1>
      <p class="muted">{error}</p>
      <Button href="/" variant="primary">Back home</Button>
    </div>
  {:else if !lobby}
    <p class="loading">Loading…</p>
  {:else}
    <header class="lobby-head">
      <div class="lobby-meta">
        <span class="kicker">★ NOW PLAYING ★</span>
        <h1 class="display title">{gameTitle(lobby.game_type)}</h1>
        <p class="muted">Hosted by {lobby.host_nickname}</p>
      </div>
      <div class="code-box" aria-label="Lobby code">
        <span class="code-label">CODE</span>
        <span class="code-value">{lobby.code}</span>
      </div>
    </header>

    {#if !joined}
      <form class="join-form" on:submit|preventDefault={join} novalidate>
        <label class="field">
          <span class="field-label">Your nickname</span>
          <input bind:value={nicknameInput} maxlength="24" required placeholder="e.g. Ash" />
        </label>
        {#if error}<p class="error" role="alert">{error}</p>{/if}
        <Button type="submit" variant="primary">Join lobby</Button>
      </form>
    {:else}
      <section class="roster">
        <header class="roster-head">
          <h2 class="display">Players</h2>
          <span class="badge">{players.length} / {lobby.max_players}</span>
        </header>
        <ol class="roster-list">
          {#each players as p, i}
            <li>
              <span class="seat">{String(i + 1).padStart(2, '0')}</span>
              <span class="name">{p}</span>
              {#if p === lobby.host_nickname}<span class="tag">HOST</span>{/if}
              {#if p === nickname}<span class="tag you">YOU</span>{/if}
            </li>
          {/each}
        </ol>
        {#if error}<p class="error" role="alert">{error}</p>{/if}

        <div class="actions">
          <Button variant="primary" disabled>Start game (coming soon)</Button>
          <Button variant="ghost" on:click={leave}>Leave</Button>
        </div>
      </section>
    {/if}
  {/if}
</section>

<style>
  .page {
    padding-top: 12px;
    padding-bottom: 40px;
    max-width: 560px;
  }

  .kicker {
    display: inline-block;
    background: var(--riso-yellow);
    color: var(--ink);
    padding: 3px 10px;
    font-family: var(--font-display);
    font-size: 0.7rem;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    transform: rotate(-1.4deg);
    box-shadow: var(--shadow-sm);
    margin-bottom: 10px;
  }

  .title {
    font-family: var(--font-display);
    font-size: clamp(1.8rem, 8vw, 2.4rem);
    margin: 0 0 6px;
    line-height: 0.95;
    text-shadow: 3px 3px 0 var(--riso-red), -2px 2px 0 var(--riso-blue);
  }

  .muted { color: var(--ink-mute); margin: 0; }

  .loading {
    text-align: center;
    color: var(--ink-mute);
    padding: 40px 0;
    font-family: var(--font-body);
    letter-spacing: 0.2em;
    text-transform: uppercase;
  }

  .not-found { padding: 16px 0; display: flex; flex-direction: column; gap: 14px; align-items: flex-start; }
  .not-found .muted { margin-bottom: 4px; }

  /* Header layout: meta on top, code-box below — stacks naturally on mobile, side-by-side on wider */
  .lobby-head {
    display: flex;
    flex-direction: column;
    gap: 14px;
    margin-bottom: 22px;
  }

  .code-box {
    align-self: flex-start;
    background: var(--ink);
    color: var(--paper);
    padding: 8px 14px;
    border: 3px solid var(--ink);
    box-shadow: var(--shadow);
    transform: rotate(-1deg);
  }
  .code-label {
    display: block;
    font-family: var(--font-body);
    font-size: 0.62rem;
    color: var(--riso-yellow);
    letter-spacing: 0.32em;
    text-transform: uppercase;
  }
  .code-value {
    display: block;
    font-family: var(--font-display);
    font-size: 1.6rem;
    letter-spacing: 0.18em;
    color: var(--paper);
    line-height: 1;
  }

  /* Join form */
  .join-form { display: flex; flex-direction: column; gap: 14px; }

  .field { display: flex; flex-direction: column; gap: 8px; }
  .field-label {
    font-family: var(--font-body);
    font-size: 0.72rem;
    text-transform: uppercase;
    letter-spacing: 0.22em;
  }
  .field input {
    background: var(--paper-warm);
    border: 3px solid var(--ink);
    color: var(--ink);
    padding: 12px 14px;
    font-family: var(--font-body);
    font-size: 1rem;
    min-height: 52px;
    box-shadow: var(--shadow-sm);
    transition: background 0.15s, transform 0.12s, box-shadow 0.12s;
  }
  .field input:focus {
    outline: none;
    background: var(--riso-yellow);
    transform: translate(-1px, -1px);
    box-shadow: var(--shadow);
  }

  /* Roster */
  .roster-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    border-bottom: 3px solid var(--ink);
    padding-bottom: 8px;
    margin-bottom: 14px;
  }
  .roster-head h2 {
    font-family: var(--font-display);
    font-size: 1.4rem;
    margin: 0;
    text-transform: uppercase;
  }
  .badge {
    background: var(--ink);
    color: var(--riso-yellow);
    font-family: var(--font-body);
    font-size: 0.7rem;
    padding: 3px 10px;
    letter-spacing: 0.2em;
    text-transform: uppercase;
  }

  .roster-list {
    list-style: none;
    padding: 0;
    margin: 0 0 22px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    counter-reset: seat;
  }
  .roster-list li {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 12px;
    align-items: center;
    background: var(--paper-deep);
    border: 3px solid var(--ink);
    padding: 10px 14px;
    box-shadow: var(--shadow-sm);
  }
  .seat {
    font-family: var(--font-body);
    font-size: 0.78rem;
    letter-spacing: 0.18em;
    color: var(--riso-red);
  }
  .name {
    font-family: var(--font-display);
    font-size: 1.05rem;
    text-transform: uppercase;
    letter-spacing: -0.005em;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tag {
    font-family: var(--font-body);
    font-size: 0.6rem;
    background: var(--ink);
    color: var(--paper);
    padding: 2px 8px;
    letter-spacing: 0.2em;
    text-transform: uppercase;
  }
  .tag.you { background: var(--riso-blue); }

  .actions {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .error {
    color: var(--paper);
    background: var(--riso-red);
    border: 3px solid var(--ink);
    padding: 8px 12px;
    margin: 0;
    box-shadow: var(--shadow-sm);
  }

  @media (min-width: 500px) {
    .lobby-head {
      flex-direction: row;
      justify-content: space-between;
      align-items: flex-start;
      gap: 18px;
    }
    .code-value { font-size: 1.8rem; }
    .roster-list li { padding: 12px 16px; }
    .name { font-size: 1.15rem; }
    .actions { flex-direction: row; flex-wrap: wrap; }
    .actions :global(.btn) { flex: 1 1 auto; }
  }
</style>

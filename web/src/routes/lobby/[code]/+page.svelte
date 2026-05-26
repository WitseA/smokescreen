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

  onDestroy(() => {
    client?.close();
  });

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
      onClose() {
        joined = false;
      },
      onError() {
        error = 'Connection lost';
      }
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
</script>

<section class="page container">
  {#if error && !lobby}
    <h1 class="display">Lobby not found</h1>
    <p class="muted">{error}</p>
    <Button href="/" variant="ghost">Back home</Button>
  {:else if !lobby}
    <p class="muted">Loading…</p>
  {:else}
    <header class="lobby-header">
      <div>
        <h1 class="display">Lobby</h1>
        <p class="muted">Game · {lobby.game_type.replace('_', ' ')}</p>
      </div>
      <div class="code-box" aria-label="Lobby code">
        <span class="label">Code</span>
        <span class="value">{lobby.code}</span>
      </div>
    </header>

    {#if !joined}
      <form class="join-form" on:submit|preventDefault={join}>
        <label>
          <span>Your nickname</span>
          <input bind:value={nicknameInput} maxlength="24" required placeholder="e.g. Ash" />
        </label>
        {#if error}<p class="error" role="alert">{error}</p>{/if}
        <Button type="submit" variant="primary">Join lobby</Button>
      </form>
    {:else}
      <section class="roster">
        <header>
          <h2 class="display">Players</h2>
          <span class="muted">{players.length} / {lobby.max_players}</span>
        </header>
        <ul>
          {#each players as p}
            <li>
              <span class="dot" aria-hidden="true" />
              <span>{p}</span>
              {#if p === lobby.host_nickname}<span class="host-tag">host</span>{/if}
            </li>
          {/each}
        </ul>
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
    padding: 24px 20px 40px;
    max-width: 520px;
  }

  .lobby-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
    margin-bottom: 24px;
  }
  .lobby-header h1 {
    margin: 0;
    font-size: 1.8rem;
  }
  .lobby-header p {
    margin: 2px 0 0;
    text-transform: capitalize;
  }

  .code-box {
    background: var(--bg-elev);
    border: 1px solid var(--ember-soft);
    border-radius: var(--radius);
    padding: 8px 14px;
    text-align: center;
  }
  .code-box .label {
    display: block;
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.2em;
    color: var(--text-mute);
  }
  .code-box .value {
    font-family: 'JetBrains Mono', 'Menlo', monospace;
    font-size: 1.4rem;
    letter-spacing: 0.25em;
    color: var(--ember-glow);
  }

  .join-form {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .join-form label {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .join-form span {
    font-size: 0.85rem;
    text-transform: uppercase;
    letter-spacing: 0.18em;
    color: var(--text-dim);
  }
  .join-form input {
    background: var(--bg-elev);
    border: 1px solid var(--smoke);
    border-radius: var(--radius);
    color: var(--text);
    padding: 14px 16px;
    font-size: 1rem;
    min-height: 48px;
  }
  .join-form input:focus {
    outline: none;
    border-color: var(--ember);
    box-shadow: 0 0 0 4px var(--ember-soft);
  }

  .roster header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 12px;
  }
  .roster h2 {
    margin: 0;
    font-size: 1.4rem;
  }
  .roster ul {
    list-style: none;
    padding: 0;
    margin: 0 0 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .roster li {
    display: flex;
    align-items: center;
    gap: 12px;
    background: var(--bg-elev);
    border: 1px solid var(--smoke);
    border-radius: var(--radius);
    padding: 12px 14px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--ember-glow);
    box-shadow: 0 0 8px var(--ember-soft);
  }
  .host-tag {
    margin-left: auto;
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.2em;
    color: var(--text-mute);
  }

  .actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }

  .error {
    color: var(--ember-glow);
    margin: 0;
  }
</style>

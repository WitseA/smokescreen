<script lang="ts">
  import { goto } from '$app/navigation';
  import Button from '$lib/components/Button.svelte';
  import { createLobby, type GameType } from '$lib/api';
  import { loadNickname, saveNickname } from '$lib/storage';

  let nickname = loadNickname();
  let gameType: GameType = 'secret_hitler';
  let error = '';
  let submitting = false;

  const games: Array<{ value: GameType; label: string; num: string; tone: 'red' | 'blue' | 'yellow' }> = [
    { value: 'secret_hitler', label: 'Secret Hitler', num: '№ 01', tone: 'red' },
    { value: 'wavelength', label: 'Wavelength', num: '№ 02', tone: 'blue' },
    { value: 'impostor', label: 'Impostor', num: '№ 03', tone: 'yellow' }
  ];

  async function submit() {
    const trimmed = nickname.trim();
    if (!trimmed) {
      error = 'Pick a nickname';
      return;
    }
    submitting = true;
    error = '';
    try {
      saveNickname(trimmed);
      const { code } = await createLobby(trimmed, gameType);
      await goto(`/lobby/${code}`);
    } catch (e) {
      error = e instanceof Error ? e.message : 'Could not create lobby';
    } finally {
      submitting = false;
    }
  }
</script>

<section class="page container">
  <header class="page-head">
    <span class="kicker">★ NEW LOBBY ★</span>
    <h1 class="display title">Open the&nbsp;Door</h1>
    <p class="muted">Pick a name and a game. You'll get a 6-character code to share.</p>
  </header>

  <form on:submit|preventDefault={submit} class="form" novalidate>
    <label class="field">
      <span class="field-label">Your nickname</span>
      <input
        bind:value={nickname}
        maxlength="24"
        autocomplete="nickname"
        placeholder="e.g. Ash"
        required
      />
    </label>

    <fieldset class="field">
      <legend class="field-label">Game</legend>
      <div class="choices">
        {#each games as g}
          <label class="choice tone-{g.tone}" class:selected={gameType === g.value}>
            <input type="radio" name="game" value={g.value} bind:group={gameType} />
            <span class="choice-num">{g.num}</span>
            <span class="choice-label">{g.label}</span>
            <span class="choice-mark" aria-hidden="true">✕</span>
          </label>
        {/each}
      </div>
    </fieldset>

    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}

    <Button type="submit" variant="primary" disabled={submitting}>
      {submitting ? 'Opening lobby…' : 'Open lobby'}
    </Button>
  </form>
</section>

<style>
  .page {
    padding-top: 12px;
    padding-bottom: 40px;
    max-width: 520px;
  }

  .page-head { margin-bottom: 26px; }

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
    margin-bottom: 14px;
  }

  .title {
    font-family: var(--font-display);
    font-size: clamp(2rem, 9vw, 2.6rem);
    margin: 6px 0 8px;
    line-height: 0.95;
    text-shadow: 3px 3px 0 var(--riso-red), -2px 2px 0 var(--riso-blue);
  }

  .muted { color: var(--ink-mute); margin: 0; }

  .form {
    display: flex;
    flex-direction: column;
    gap: 22px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 8px;
    border: none;
    margin: 0;
    padding: 0;
  }

  .field-label {
    font-family: var(--font-body);
    font-size: 0.72rem;
    text-transform: uppercase;
    letter-spacing: 0.22em;
    color: var(--ink);
    padding: 0;
  }

  .form input:not([type='radio']) {
    background: var(--paper-warm);
    border: 3px solid var(--ink);
    color: var(--ink);
    padding: 12px 14px;
    font-family: var(--font-body);
    font-size: 1rem;
    min-height: 52px;
    box-shadow: 4px 4px 0 var(--ink);
    transition: background 0.15s, transform 0.12s, box-shadow 0.12s;
  }
  .form input:focus {
    outline: none;
    background: var(--riso-yellow);
    transform: translate(-1px, -1px);
    box-shadow: 5px 5px 0 var(--ink);
  }

  .choices {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .choice {
    position: relative;
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    border: 3px solid var(--ink);
    background: var(--paper-deep);
    cursor: pointer;
    box-shadow: 4px 4px 0 var(--ink);
    transition: transform 0.12s, box-shadow 0.12s, background 0.12s;
    min-height: 56px;
  }
  .choice:hover {
    transform: translate(-1px, -1px);
    box-shadow: 5px 5px 0 var(--ink);
  }
  .choice input[type='radio'] {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .choice.tone-red    { background: #f6d5d5; }
  .choice.tone-blue   { background: #d9def8; }
  .choice.tone-yellow { background: #fbeaa0; }

  .choice.selected {
    background: var(--ink);
    color: var(--paper);
  }
  .choice.selected .choice-num { color: var(--riso-yellow); }
  .choice.selected .choice-mark { color: var(--riso-yellow); opacity: 1; }

  .choice-num {
    font-family: var(--font-body);
    font-size: 0.72rem;
    letter-spacing: 0.18em;
    color: var(--ink);
    text-transform: uppercase;
    white-space: nowrap;
  }
  .choice-label {
    font-family: var(--font-display);
    font-size: 1.05rem;
    text-transform: uppercase;
    letter-spacing: -0.005em;
  }
  .choice-mark {
    color: var(--ink);
    opacity: 0;
    font-family: var(--font-display);
    font-size: 1.1rem;
    transition: opacity 0.15s;
  }

  .error {
    color: var(--paper);
    background: var(--riso-red);
    border: 3px solid var(--ink);
    padding: 8px 12px;
    margin: 0;
    font-weight: 500;
    box-shadow: var(--shadow-sm);
  }

  @media (min-width: 500px) {
    .title { font-size: clamp(2.4rem, 7vw, 3rem); }
    .choice { padding: 14px 16px; box-shadow: 5px 5px 0 var(--ink); }
    .choice-label { font-size: 1.15rem; }
  }
</style>

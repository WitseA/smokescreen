<script lang="ts">
  import { goto } from '$app/navigation';
  import Button from '$lib/components/Button.svelte';
  import { createLobby, type GameType } from '$lib/api';
  import { loadNickname, saveNickname } from '$lib/storage';

  let nickname = loadNickname();
  let gameType: GameType = 'secret_hitler';
  let error = '';
  let submitting = false;

  const games: Array<{ value: GameType; label: string }> = [
    { value: 'secret_hitler', label: 'Secret Hitler' },
    { value: 'wavelength', label: 'Wavelength' },
    { value: 'impostor', label: 'Impostor' }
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
  <h1 class="display">Create a lobby</h1>
  <p class="muted">Pick a name and a game. You'll get a 6-character code to share.</p>

  <form on:submit|preventDefault={submit} class="form">
    <label class="field">
      <span>Your nickname</span>
      <input
        bind:value={nickname}
        maxlength="24"
        autocomplete="nickname"
        placeholder="e.g. Ash"
        required
      />
    </label>

    <fieldset class="field">
      <legend>Game</legend>
      <div class="choices">
        {#each games as g}
          <label class="choice" class:selected={gameType === g.value}>
            <input type="radio" name="game" value={g.value} bind:group={gameType} />
            <span>{g.label}</span>
          </label>
        {/each}
      </div>
    </fieldset>

    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}

    <Button type="submit" variant="primary" disabled={submitting}>
      {submitting ? 'Creating…' : 'Create lobby'}
    </Button>
  </form>
</section>

<style>
  .page {
    padding: 24px 20px 40px;
    max-width: 480px;
  }

  h1 {
    font-size: 2rem;
    margin: 0 0 6px;
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: 20px;
    margin-top: 24px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 8px;
    border: none;
    margin: 0;
    padding: 0;
  }

  .field span,
  .field legend {
    font-size: 0.85rem;
    text-transform: uppercase;
    letter-spacing: 0.18em;
    color: var(--text-dim);
    padding: 0;
  }

  input[type='text'],
  .field input:not([type='radio']) {
    background: var(--bg-elev);
    border: 1px solid var(--smoke);
    border-radius: var(--radius);
    color: var(--text);
    padding: 14px 16px;
    font-size: 1rem;
    min-height: 48px;
    transition: border-color 0.18s ease, box-shadow 0.18s ease;
  }
  .field input:focus {
    outline: none;
    border-color: var(--ember);
    box-shadow: 0 0 0 4px var(--ember-soft);
  }

  .choices {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .choice {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    border: 1px solid var(--smoke);
    border-radius: var(--radius);
    background: var(--bg-elev);
    cursor: pointer;
    transition: border-color 0.18s ease, background 0.18s ease;
  }
  .choice:hover {
    border-color: var(--text-dim);
  }
  .choice.selected {
    border-color: var(--ember);
    background: var(--smoke-soft);
  }
  .choice input {
    accent-color: var(--ember);
  }

  .error {
    color: var(--ember-glow);
    margin: 0;
  }
</style>

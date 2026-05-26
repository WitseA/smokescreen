<script lang="ts">
  import { goto } from '$app/navigation';
  import Button from '$lib/components/Button.svelte';
  import CodeInput from '$lib/components/CodeInput.svelte';
  import GameCard from '$lib/components/GameCard.svelte';

  let code = '';
  let joinError = '';

  function handleJoin() {
    if (code.length !== 6) {
      joinError = 'Enter a 6-character code';
      return;
    }
    joinError = '';
    goto(`/lobby/${code}`);
  }

  const games = [
    {
      title: 'Secret Hitler',
      tagline: 'Fascists in disguise. Liberals scrambling. One wrong vote ends it.',
      players: '5–10 players'
    },
    {
      title: 'Wavelength',
      tagline: 'Read your team. Land the needle. Hot or cold?',
      players: '3–10 players'
    },
    {
      title: 'Impostor',
      tagline: 'One of you is faking. Find them before they strike.',
      players: '4–10 players'
    }
  ];
</script>

<section class="hero container">
  <h1 class="title display">
    <span>SMOKE</span><span class="accent">SCREEN</span>
  </h1>
  <p class="tagline">Lie. Bluff. Win.</p>

  <div class="cta">
    <Button href="/lobby/new" variant="primary">Create lobby</Button>

    <form class="join" on:submit|preventDefault={handleJoin} aria-label="Join lobby">
      <CodeInput bind:value={code} on:complete={handleJoin} />
      <Button type="submit" variant="ghost">Join</Button>
    </form>
    {#if joinError}
      <p class="error" role="alert">{joinError}</p>
    {/if}
  </div>
</section>

<section class="games container">
  <header class="games-header">
    <h2 class="display">The games</h2>
    <span class="muted">More coming</span>
  </header>
  <div class="games-strip" role="list">
    {#each games as g}
      <GameCard title={g.title} tagline={g.tagline} players={g.players} />
    {/each}
  </div>
</section>

<style>
  .hero {
    padding: 40px 20px 56px;
    text-align: center;
  }

  .title {
    font-size: clamp(2.6rem, 11vw, 4.4rem);
    margin: 8px 0 4px;
    line-height: 1.05;
    letter-spacing: 0.04em;
  }

  .title .accent {
    color: var(--ember);
    text-shadow: 0 0 24px var(--ember-soft);
  }

  .tagline {
    font-family: var(--font-display);
    font-style: italic;
    font-size: 1.2rem;
    color: var(--text-dim);
    margin: 4px 0 32px;
    letter-spacing: 0.04em;
  }

  .cta {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 14px;
    max-width: 420px;
    margin: 0 auto;
  }

  .join {
    display: flex;
    gap: 10px;
    align-items: stretch;
  }

  .join :global(.code) {
    flex: 1;
  }

  .error {
    color: var(--ember-glow);
    font-size: 0.9rem;
    margin: 4px 0 0;
  }

  .games {
    padding: 36px 0 0;
  }

  .games-header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    padding: 0 20px;
    margin-bottom: 16px;
  }

  .games-header h2 {
    margin: 0;
    font-size: 1.6rem;
  }

  .games-strip {
    display: flex;
    gap: 14px;
    overflow-x: auto;
    padding: 4px 20px 20px;
    scroll-snap-type: x mandatory;
    -webkit-overflow-scrolling: touch;
  }

  .games-strip :global(.card) {
    scroll-snap-align: start;
    width: min(80vw, 280px);
  }

  @media (min-width: 720px) {
    .games-strip {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      overflow: visible;
    }
    .games-strip :global(.card) {
      width: auto;
    }
  }
</style>

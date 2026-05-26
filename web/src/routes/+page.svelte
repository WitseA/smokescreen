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
      players: '5–10 PLAYERS',
      num: '№ 01',
      tone: 'red' as const
    },
    {
      title: 'Wavelength',
      tagline: 'Read your team. Land the needle. Hot or cold?',
      players: '3–10 PLAYERS',
      num: '№ 02',
      tone: 'blue' as const
    },
    {
      title: 'Impostor',
      tagline: 'One of you is faking. Find them before they strike.',
      players: '4–10 PLAYERS',
      num: '№ 03',
      tone: 'yellow' as const
    }
  ];
</script>

<section class="meta-row container">
  <span class="meta-tag red">↳ PARTY GAMES / BLUFFING</span>
  <span class="meta-tag blue">2–10 PLAYERS</span>
</section>

<section class="hero container">
  <span class="kicker">★ NEW DEAL ★</span>
  <h1 class="title">
    <span class="line-1">SMOKE</span>
    <span class="line-2">SCREEN</span>
  </h1>
  <p class="tagline-block">
    <span class="bar" aria-hidden="true"></span>
    <span class="word red">Lie.</span>
    <span class="word">Bluff.</span>
    <span class="word blue">Win.</span>
  </p>
</section>

<section class="actions container">
  <Button href="/lobby/new" variant="primary">Start a new lobby</Button>

  <form class="join" on:submit|preventDefault={handleJoin} aria-label="Join lobby">
    <CodeInput bind:value={code} on:complete={handleJoin} />
    <button class="btn-join" type="submit">Join</button>
  </form>
  {#if joinError}
    <p class="error" role="alert">{joinError}</p>
  {/if}
</section>

<section class="games container">
  <header class="games-header">
    <h2 class="display">The Bill</h2>
    <span class="badge">{games.length} GAMES</span>
  </header>
  <div class="games" role="list">
    {#each games as g}
      <GameCard {...g} />
    {/each}
  </div>
</section>

<style>
  .meta-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    padding-top: 10px;
    padding-bottom: 14px;
    font-size: 0.62rem;
    text-transform: uppercase;
    letter-spacing: 0.2em;
  }
  .meta-tag.red { color: var(--riso-red); }
  .meta-tag.blue { color: var(--riso-blue); }

  /* HERO ============================================================== */
  .hero {
    padding-top: 12px;
    padding-bottom: 24px;
    position: relative;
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
    transform: rotate(-1.6deg);
    box-shadow: var(--shadow-sm);
    margin-bottom: 16px;
  }

  .title {
    font-family: var(--font-display);
    font-weight: 900;
    text-transform: uppercase;
    margin: 0;
    line-height: 0.85;
    letter-spacing: -0.025em;
    color: var(--ink);
    font-size: clamp(3.2rem, 19vw, 7rem);
  }

  .line-1 {
    display: block;
    text-shadow: 3px 3px 0 var(--riso-red), -2px 2px 0 var(--riso-blue);
  }

  .line-2 {
    display: block;
    margin-top: -0.08em;
    margin-left: 0.25em;
    color: var(--paper);
    -webkit-text-stroke: 2px var(--ink);
    text-shadow: 3px 3px 0 var(--riso-blue), -2px 2px 0 var(--riso-yellow);
  }

  .tagline-block {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 22px 0 0;
    font-family: var(--font-accent);
    font-style: italic;
    font-weight: 900;
    font-size: 1.35rem;
    color: var(--ink);
    flex-wrap: wrap;
  }
  .bar {
    flex-shrink: 0;
    width: 36px;
    height: 5px;
    background: var(--ink);
  }
  .word.red { color: var(--riso-red); }
  .word.blue { color: var(--riso-blue); }

  /* ACTIONS =========================================================== */
  .actions {
    padding-top: 4px;
    padding-bottom: 8px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .join {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 10px;
    align-items: stretch;
  }

  .btn-join {
    border: 3px solid var(--ink);
    background: var(--riso-blue);
    color: var(--paper);
    font-family: var(--font-display);
    font-weight: 900;
    font-size: 0.95rem;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    padding: 0 18px;
    cursor: pointer;
    box-shadow: 4px 4px 0 var(--ink);
    transition: transform 0.12s, box-shadow 0.12s, background 0.12s;
    min-height: 52px;
    min-width: 80px;
  }
  .btn-join:hover {
    background: var(--ink);
    transform: translate(-2px, -2px);
    box-shadow: 6px 6px 0 var(--ink);
  }
  .btn-join:active {
    transform: translate(2px, 2px);
    box-shadow: 1px 1px 0 var(--ink);
  }

  .error {
    color: var(--riso-red);
    font-size: 0.85rem;
    margin: 4px 0 0;
    font-weight: 500;
  }

  /* GAMES ============================================================= */
  .games {
    display: grid;
    grid-template-columns: 1fr;
    gap: 12px;
  }

  .games-header {
    display: flex;
    align-items: center;
    gap: 14px;
    margin: 36px 0 12px;
    padding-bottom: 8px;
    border-bottom: 3px solid var(--ink);
  }

  .games-header h2 {
    font-family: var(--font-display);
    font-size: 1.4rem;
    margin: 0;
    text-transform: uppercase;
    letter-spacing: -0.01em;
  }

  .badge {
    background: var(--ink);
    color: var(--riso-yellow);
    font-family: var(--font-body);
    font-size: 0.65rem;
    padding: 3px 8px;
    letter-spacing: 0.2em;
    text-transform: uppercase;
  }

  /* RESPONSIVE TUNING ================================================ */
  @media (min-width: 500px) {
    .meta-row { font-size: 0.68rem; padding-top: 14px; padding-bottom: 18px; }
    .kicker { font-size: 0.78rem; padding: 4px 12px; }
    .tagline-block { font-size: 1.6rem; gap: 12px; }
    .bar { width: 50px; height: 6px; }
    .btn-join { font-size: 1.05rem; box-shadow: 5px 5px 0 var(--ink); }
    .games-header h2 { font-size: 1.6rem; }
  }

  @media (min-width: 720px) {
    .games {
      grid-template-columns: repeat(3, 1fr);
      gap: 14px;
    }
    .hero { padding-top: 20px; padding-bottom: 32px; }
  }

  /* Tiny phones — pull back the most aggressive bits */
  @media (max-width: 360px) {
    .line-2 { margin-left: 0.15em; }
    .tagline-block { font-size: 1.2rem; gap: 8px; }
    .bar { width: 28px; height: 4px; }
    .btn-join { font-size: 0.85rem; padding: 0 14px; min-width: 70px; }
  }
</style>

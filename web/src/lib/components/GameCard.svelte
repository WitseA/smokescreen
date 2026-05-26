<script lang="ts">
  export let title: string;
  export let tagline: string;
  export let players: string;
  export let num: string = '';
  export let available = false;
  /** Background color variant — Riso cards rotate through paper-tinted fills */
  export let tone: 'red' | 'blue' | 'yellow' | 'plain' = 'plain';
</script>

<article class="card tone-{tone}" class:available>
  <header>
    <h3>{title}</h3>
    {#if num}<span class="num">{num}</span>{/if}
  </header>
  <p class="tagline">{tagline}</p>
  <footer>
    <span class="meta">{players}</span>
    <span class="status">{available ? 'Ready' : 'Coming Soon'}</span>
  </footer>
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    border: 3px solid var(--ink);
    background: var(--paper-deep);
    padding: 14px 16px 12px;
    box-shadow: 4px 4px 0 var(--ink);
    transition: transform 0.12s, box-shadow 0.12s, background 0.12s;
    min-width: 0;
  }

  .card:hover {
    transform: translate(-2px, -2px);
    box-shadow: 6px 6px 0 var(--ink);
  }

  .tone-red    { background: #f6d5d5; }
  .tone-blue   { background: #d9def8; }
  .tone-yellow { background: #fbeaa0; }
  .tone-plain  { background: var(--paper-deep); }

  header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 10px;
  }

  h3 {
    font-family: var(--font-display);
    font-weight: 900;
    font-size: 1.25rem;
    margin: 0;
    text-transform: uppercase;
    letter-spacing: -0.01em;
    line-height: 1;
  }

  .num {
    font-family: var(--font-body);
    font-size: 0.65rem;
    letter-spacing: 0.2em;
    color: var(--ink);
    white-space: nowrap;
  }

  .tagline {
    font-family: var(--font-body);
    font-size: 0.82rem;
    line-height: 1.4;
    color: var(--ink);
    margin: 0;
  }

  footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    margin-top: 2px;
  }

  .meta {
    font-family: var(--font-body);
    font-size: 0.65rem;
    color: var(--ink-soft);
    letter-spacing: 0.15em;
    text-transform: uppercase;
  }

  .status {
    background: var(--ink);
    color: var(--paper);
    font-family: var(--font-body);
    font-size: 0.6rem;
    letter-spacing: 0.18em;
    text-transform: uppercase;
    padding: 3px 8px;
  }
  .card.available .status {
    background: var(--riso-green);
    color: var(--paper);
  }

  @media (min-width: 500px) {
    .card {
      padding: 16px 18px 14px;
      box-shadow: 5px 5px 0 var(--ink);
    }
    .card:hover {
      box-shadow: 7px 7px 0 var(--ink);
    }
    h3 { font-size: 1.4rem; }
    .tagline { font-size: 0.88rem; }
  }
</style>

<script lang="ts">
  export let title: string;
  export let tagline: string;
  export let players: string;
  export let available = false;
</script>

<article class="card" class:available>
  <header>
    <h3>{title}</h3>
    <span class="meta">{players}</span>
  </header>
  <p class="tagline">{tagline}</p>
  <footer>
    <span class="status">{available ? 'Ready' : 'Coming soon'}</span>
  </footer>
</article>

<style>
  .card {
    background: linear-gradient(180deg, var(--bg-elev) 0%, var(--bg-elev-2) 100%);
    border: 1px solid var(--smoke);
    border-radius: var(--radius-lg);
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 220px;
    flex: 0 0 auto;
    transition: border-color 0.2s ease, transform 0.2s ease;
  }

  .card.available {
    border-color: var(--ember-soft);
  }

  .card:hover {
    border-color: var(--text-dim);
  }

  header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
  }

  h3 {
    margin: 0;
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1.4rem;
    letter-spacing: 0.02em;
  }

  .meta {
    color: var(--text-mute);
    font-size: 0.8rem;
    white-space: nowrap;
  }

  .tagline {
    margin: 0;
    color: var(--text-dim);
    font-size: 0.95rem;
    min-height: 2.6em;
  }

  footer {
    margin-top: auto;
    display: flex;
    justify-content: flex-end;
  }

  .status {
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.18em;
    color: var(--text-mute);
  }

  .card.available .status {
    color: var(--ember-glow);
  }
</style>

<script lang="ts">
  import '../app.css';
</script>

<header class="topbar">
  <a class="brand" href="/">
    <span class="dot" aria-hidden="true">◍</span>
    <span class="mark">SMOKESCREEN</span>
  </a>
  <span class="issue">№&nbsp;001</span>
</header>

<main>
  <slot />
</main>

<footer class="footbar">
  <span>© 2026 SMOKESCREEN</span>
  <span class="stamp">PRINTED IN INK</span>
</footer>

<style>
  .topbar {
    position: sticky;
    top: 0;
    z-index: 10;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 16px;
    border-bottom: 3px solid var(--ink);
    background: var(--paper);
    text-transform: uppercase;
    font-size: 0.7rem;
    letter-spacing: 0.18em;
    font-weight: 500;
  }

  .brand {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--ink);
    text-decoration: none;
  }
  .brand:hover { color: var(--ink); }

  .dot {
    color: var(--riso-red);
    font-size: 1rem;
    line-height: 1;
  }

  .mark {
    font-family: var(--font-display);
    font-weight: 900;
    font-size: 0.95rem;
    letter-spacing: 0.22em;
  }

  .issue {
    color: var(--riso-blue);
    font-family: var(--font-body);
    font-size: 0.68rem;
    letter-spacing: 0.2em;
    white-space: nowrap;
  }

  main {
    min-height: calc(100dvh - 96px);
    position: relative;
    z-index: 3;
    padding: 18px 0 48px;
  }

  .footbar {
    border-top: 3px solid var(--ink);
    padding: 14px 16px 28px;
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-family: var(--font-body);
    font-size: 0.65rem;
    text-transform: uppercase;
    letter-spacing: 0.22em;
    color: var(--ink-mute);
    position: relative;
    z-index: 3;
  }

  .stamp {
    color: var(--riso-red);
    border: 2px solid var(--riso-red);
    padding: 2px 8px;
    transform: rotate(-3deg);
    font-family: var(--font-display);
    letter-spacing: 0.15em;
    font-size: 0.6rem;
  }

  @media (min-width: 500px) {
    .topbar {
      padding: 14px 22px;
      font-size: 0.75rem;
    }
    .mark { font-size: 1rem; letter-spacing: 0.3em; }
    .footbar { padding: 16px 22px 32px; font-size: 0.7rem; }
  }
</style>

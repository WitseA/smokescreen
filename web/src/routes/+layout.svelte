<script lang="ts">
  import '../app.css';
  import SmokeBackground from '$lib/components/SmokeBackground.svelte';
</script>

<SmokeBackground />

<header class="topbar">
  <a class="brand" href="/">
    <span class="brand-mark">SMOKESCREEN</span>
  </a>
</header>

<main>
  <slot />
</main>

<footer class="footbar">
  <span>made with smoke</span>
</footer>

<style>
  .topbar {
    position: sticky;
    top: 0;
    z-index: 10;
    padding: 14px 20px;
    backdrop-filter: blur(6px);
    -webkit-backdrop-filter: blur(6px);
    background: linear-gradient(180deg, rgba(10, 10, 11, 0.7), rgba(10, 10, 11, 0));
  }

  .brand {
    color: var(--text);
    text-decoration: none;
  }

  .brand-mark {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1.1rem;
    letter-spacing: 0.35em;
  }

  main {
    min-height: calc(100dvh - 120px);
    padding: 20px 0 60px;
  }

  .footbar {
    padding: 24px 20px 40px;
    text-align: center;
    color: var(--text-mute);
    font-size: 0.8rem;
    letter-spacing: 0.2em;
    text-transform: uppercase;
  }
</style>

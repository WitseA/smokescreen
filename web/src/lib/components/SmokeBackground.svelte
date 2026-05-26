<div class="smoke" aria-hidden="true">
  <div class="layer layer-a"></div>
  <div class="layer layer-b"></div>
  <div class="vignette"></div>
  <svg class="noise" xmlns="http://www.w3.org/2000/svg">
    <filter id="smokeNoise">
      <feTurbulence type="fractalNoise" baseFrequency="0.7" numOctaves="2" stitchTiles="stitch" />
      <feColorMatrix values="0 0 0 0 0
                             0 0 0 0 0
                             0 0 0 0 0
                             0 0 0 0.55 0" />
    </filter>
    <rect width="100%" height="100%" filter="url(#smokeNoise)" />
  </svg>
</div>

<style>
  .smoke {
    position: fixed;
    inset: 0;
    z-index: -1;
    overflow: hidden;
    background: radial-gradient(
        120% 80% at 50% -10%,
        rgba(220, 38, 38, 0.12) 0%,
        rgba(220, 38, 38, 0.04) 35%,
        transparent 70%
      ),
      linear-gradient(180deg, #0d0d0f 0%, #08080a 100%);
  }

  .layer {
    position: absolute;
    inset: -10%;
    background-repeat: no-repeat;
    filter: blur(40px);
    will-change: transform, opacity;
  }

  .layer-a {
    background:
      radial-gradient(40% 30% at 30% 70%, rgba(180, 180, 200, 0.07), transparent 70%),
      radial-gradient(35% 25% at 70% 50%, rgba(120, 120, 140, 0.08), transparent 70%);
    animation: drift-a 28s ease-in-out infinite alternate;
  }

  .layer-b {
    background:
      radial-gradient(30% 25% at 80% 80%, rgba(220, 38, 38, 0.06), transparent 70%),
      radial-gradient(40% 30% at 20% 20%, rgba(60, 60, 80, 0.10), transparent 70%);
    animation: drift-b 40s ease-in-out infinite alternate;
  }

  .vignette {
    position: absolute;
    inset: 0;
    background: radial-gradient(120% 80% at 50% 50%, transparent 50%, rgba(0, 0, 0, 0.6) 100%);
    pointer-events: none;
  }

  .noise {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0.35;
    mix-blend-mode: overlay;
    pointer-events: none;
  }

  @keyframes drift-a {
    from { transform: translate3d(-2%, -1%, 0) scale(1.05); }
    to   { transform: translate3d(3%, 2%, 0) scale(1.1); }
  }

  @keyframes drift-b {
    from { transform: translate3d(2%, 1%, 0) scale(1.1); }
    to   { transform: translate3d(-3%, -2%, 0) scale(1.05); }
  }
</style>

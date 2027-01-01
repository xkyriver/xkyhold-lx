<script lang="ts">
  // Who makes the app: the same picture and words in every XKYRIVER app
  // (conventions, section 11). Only the language changes.
  import { i18n } from '../lib/i18n.svelte'

  /** Opens the site; without it, a plain link does. */
  let { open }: { open?: () => void } = $props()

  const WORDS = {
    en: {
      made: ['Made by', 'on xion'],
      facts: [['⛩️', 'Anime enthusiast'], ['🎨', '2D & 3D artist'], ['♾️', 'Systems & DevOps engineer'], ['🛠️', 'Jack of all trades'], ['📍', 'Xion']],
      apps: 'Small, free apps with no tracking. Find them all at',
      site: 'https://xkyriver.com/',
    },
    'pt-PT': {
      made: ['Feito por', 'em xion'],
      facts: [['⛩️', 'Fã de anime'], ['🎨', 'Arte 2D e 3D'], ['♾️', 'Engenharia de sistemas e DevOps'], ['🛠️', 'Um pouco de tudo'], ['📍', 'Xion']],
      apps: 'Apps pequenas, grátis e sem rastreio. Estão todas em',
      site: 'https://xkyriver.com/pt/',
    },
  }
  const w = $derived(WORDS[i18n.lang])
</script>

<img class="about-banner" src="/xkyriver.webp" alt="xkyriver" width="960" height="355" loading="lazy" />
<div class="made">
  <p class="by">{w.made[0]} <span>xkyriver</span> {w.made[1]}</p>
  <ul>
    {#each w.facts as [emoji, fact] (fact)}<li><span class="emoji" aria-hidden="true">{emoji}</span>{fact}</li>{/each}
  </ul>
  <p class="small muted">
    {w.apps}
    {#if open}<button class="link" onclick={open}>xkyriver.com</button>{:else}<a href={w.site}>xkyriver.com</a>{/if}.
  </p>
</div>

<style>
  .about-banner {
    display: block;
    width: 100%;
    height: auto;
    aspect-ratio: 5 / 2;
    object-fit: cover;
    object-position: 48% 12%;
  }

  .made {
    padding: 16px;
  }

  .by {
    font-weight: 600;
  }

  .by span {
    color: var(--accent);
  }

  ul {
    display: grid;
    gap: 4px;
    margin: 10px 0 12px;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    gap: 8px;
  }

  .emoji {
    flex: none;
    width: 22px;
    text-align: center;
  }

  a {
    color: var(--accent);
  }
</style>

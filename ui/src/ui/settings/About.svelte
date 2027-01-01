<script lang="ts">
  import { formatWhen, t } from '../../lib/i18n.svelte'
  import { app, explain, lookForUpdate, openPage, saveSettings } from '../../state/app.svelte'
  import MadeBy from '../MadeBy.svelte'
  import Row from '../Row.svelte'
  import UpdateNotice from '../UpdateNotice.svelte'

  const s = $derived(app.status?.settings)
  let looking = $state(false)
  let result = $state<{ ok: boolean; text: string } | null>(null)

  async function lookNow() {
    looking = true
    result = null
    try {
      await lookForUpdate(true)
      if (!app.update) result = { ok: true, text: t('You have the latest version.') }
    } catch (err) {
      result = { ok: false, text: explain(err) }
    } finally {
      looking = false
    }
  }
</script>

{#if app.update}
  <UpdateNotice withNotNow={false} />
{/if}
{#if result && (!result.ok || !app.update)}
  <div class="banner {result.ok ? 'ok' : 'warn'}" role="status"><span>{result.text}</span></div>
{/if}

<div class="group">
  <p class="part">{t('XkyHold-lx backs up your home folder, encrypted, to your own Google Drive or to a disk.')}</p>
  {#if app.status && s}
    <Row label={t('Version {v}', { v: app.status.version })} value={[__APP_DATE__ && t('Published on {date}', { date: __APP_DATE__ }), s.update_checked && t('Last looked: {when}', { when: formatWhen(s.update_checked) })].filter(Boolean).join(' · ')}>
      <button class="btn" onclick={lookNow} disabled={looking}>{looking ? t('Looking…') : t('Check now')}</button>
    </Row>
    <Row label={t('Tell me when a new version is available')} control="updates">
      <input id="updates" type="checkbox" checked={s.check_updates} onchange={(e) => saveSettings({ check_updates: e.currentTarget.checked })} />
    </Row>
  {/if}
</div>
<p class="small muted">
  {t('Once a day, XkyHold-lx reads a public file on GitHub to see the latest version. Nothing about you or your backup is sent.')}
</p>

<div class="group">
  <MadeBy open={() => openPage('apps')} />
  <div class="part links small">
    <button class="link" onclick={() => openPage('privacy')}>{t('Privacy')}</button>
    <button class="link" onclick={() => openPage('terms')}>{t('Terms')}</button>
    <button class="link" onclick={() => openPage('source')}>{t('Source code')}</button>
    <button class="link" onclick={() => openPage('mail')}>privacy@xkyhold.xkyriver.com</button>
  </div>
</div>

<style>
  .part {
    padding: 16px;
  }

  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    border-top: 1px solid var(--border);
  }
</style>

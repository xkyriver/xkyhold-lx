<script lang="ts">
  // A short list with what each thing is set to. What needs more room has
  // its own page (`app.page`); problems always show in the list itself.
  import { tick, untrack } from 'svelte'
  import { api } from '../lib/api'
  import type { Settings } from '../lib/api'
  import { formatWhen, LANGUAGES, t } from '../lib/i18n.svelte'
  import { KEEP_CHOICES, REMINDER_CHOICES } from '../lib/reminder'
  import { app, saveSettings } from '../state/app.svelte'
  import type { Page } from '../state/app.svelte'
  import Icon from './Icon.svelte'
  import Row from './Row.svelte'
  import What from './What.svelte'
  import About from './settings/About.svelte'
  import Check from './settings/Check.svelte'
  import Password from './settings/Password.svelte'
  import Place from './settings/Place.svelte'

  const status = $derived(app.status!)
  const s = $derived(status.settings)
  const target = $derived(s.backup)

  const TITLES: Record<Page, string> = {
    // i18n-keys
    what: 'What to save',
    check: 'Check backup',
    place: 'Where your backup is',
    password: 'Password',
    about: 'Version and updates',
  }
  const AUTOMATIC: { id: Settings['automatic']; label: string }[] = [
    // i18n-keys
    { id: 'off', label: 'Off' },
    { id: 'hourly', label: 'Every hour' },
    { id: 'daily', label: 'Every day' },
    { id: 'weekly', label: 'Every week' },
  ]
  const reminderLabel = (days: number) =>
    days === 0 ? t('Never') : days === 1 ? t('Every day') : days === 7 ? t('Every week') : t('Every {n} days', { n: days })
  const keepLabel = (months: number) =>
    months === 0 ? t('Forever') : months === 12 ? t('At least a year') : t('At least {n} months', { n: months })

  // Chosen folders that a backup would not save.
  let unsaved = $state(0)
  $effect(() => {
    const what = $state.snapshot(s.what)
    let stale = false
    if (app.page || what.only.length === 0) unsaved = 0
    else api.unsavedChosen(what).then((u) => !stale && (unsaved = u.missing.length + u.left_out.length), () => {})
    return () => (stale = true)
  })
  const whatValue = $derived.by(() => {
    if (unsaved > 0) return unsaved === 1 ? t('1 folder you chose is not saved') : t('{n} folders you chose are not saved', { n: unsaved })
    const { only, leave_out, presets, patterns } = s.what
    if (only.length === 0)
      return leave_out.length + presets.length + patterns.length > 0 ? t('Whole home folder, except what you left out') : t('Whole home folder')
    return only.length > 3 ? t('{names} and {n} more', { names: only.slice(0, 3).join(', '), n: only.length - 3 }) : only.join(', ')
  })
  const checkValue = $derived(
    app.job?.kind === 'check'
      ? t('Checking…')
      : !s.last_check
        ? t('Not checked yet')
        : s.last_check.ok
          ? t('{when}, no problems', { when: formatWhen(s.last_check.time) })
          : t('{when}, problems found', { when: formatWhen(s.last_check.time) }),
  )

  // To the top and the title on opening a page; back to its line after.
  let before: Page | null = null
  $effect(() => {
    const page = app.page
    const from = untrack(() => before)
    before = page
    if (page === from) return
    void tick().then(() => {
      if (page) window.scrollTo(0, 0)
      document.getElementById(page ? 'page-title' : `line-${from}`)?.focus()
    })
  })
</script>

{#if app.page}
  <div class="head">
    <button class="back" onclick={() => (app.page = null)}><Icon name="back" size={18} />{t('Settings')}</button>
    <h1 id="page-title" tabindex="-1">{t(TITLES[app.page])}</h1>
  </div>
  {#if app.page === 'what'}
    <What what={s.what} change={(what) => saveSettings({ what })} />
  {:else if app.page === 'check'}
    <Check />
  {:else if app.page === 'place'}
    <Place />
  {:else if app.page === 'password'}
    <Password />
  {:else}
    <About />
  {/if}
{:else}
  <section class="stack tight">
    <h2 class="group-title">{t('Backup')}</h2>
    <div class="group">
      <Row icon="folder" id="line-what" label={t('What to save')} value={whatValue} warn={unsaved > 0} open={() => (app.page = 'what')} />
      <Row
        icon="clock"
        label={t('Automatic backup')}
        control="automatic"
        value={s.automatic === 'off' && !status.remembered ? t('First, let this computer open the backup without the password.') : ''}
      >
        {#if s.automatic === 'off' && !status.remembered}
          <button class="btn" onclick={() => (app.page = 'password')}>{t('Password')}</button>
        {:else}
          <select id="automatic" value={s.automatic} onchange={(e) => saveSettings({ automatic: e.currentTarget.value as Settings['automatic'] })}>
            {#each AUTOMATIC as choice (choice.id)}<option value={choice.id}>{t(choice.label)}</option>{/each}
          </select>
        {/if}
      </Row>
      {#if s.automatic !== 'off'}
        <Row icon="bell" label={t('Tell me when it goes well')} control="success" value={t('Problems are always said.')}>
          <input id="success" type="checkbox" checked={s.notify_success} onchange={(e) => saveSettings({ notify_success: e.currentTarget.checked })} />
        </Row>
      {:else}
        <Row icon="bell" label={t('Remind me to back up')} control="remind">
          <select id="remind" value={s.remind_days} onchange={(e) => saveSettings({ remind_days: Number(e.currentTarget.value) })}>
            {#each REMINDER_CHOICES as days (days)}<option value={days}>{reminderLabel(days)}</option>{/each}
          </select>
        </Row>
      {/if}
      <Row
        icon="layers"
        label={t('Keep backups')}
        control="keep"
        value={s.keep_months === 0
          ? ''
          : target?.kind === 'drive'
            ? t('Older ones go to the Google Drive trash for 30 days. The latest always stays.')
            : t('Older ones go to the backup’s trash folder for 30 days. The latest always stays.')}
      >
        <select id="keep" value={s.keep_months} onchange={(e) => saveSettings({ keep_months: Number(e.currentTarget.value) })}>
          {#each KEEP_CHOICES as months (months)}<option value={months}>{keepLabel(months)}</option>{/each}
        </select>
      </Row>
      <Row
        icon="shield"
        id="line-check"
        label={t('Check backup')}
        value={checkValue}
        warn={!!s.last_check && !s.last_check.ok && app.job?.kind !== 'check'}
        open={() => (app.page = 'check')}
      />
    </div>
    {#if !status.timer && (s.automatic !== 'off' || s.remind_days > 0)}
      <div class="banner warn">
        <span>{t('Reminders and automatic backups cannot run with this window closed: this system has no systemd user timers.')}</span>
      </div>
    {/if}
  </section>

  <section class="stack tight">
    <h2 class="group-title">{t('Access')}</h2>
    <div class="group">
      {#if target?.kind === 'drive'}
        <Row
          icon="cloud"
          id="line-place"
          label={t('Where your backup is')}
          value={s.account ? t('Google Drive · {name}', { name: target.name }) : t('Not signed in to Google')}
          warn={!s.account}
          open={() => (app.page = 'place')}
        />
      {:else}
        <Row icon="disk" id="line-place" label={t('Where your backup is')} value={target?.path} open={() => (app.page = 'place')} />
      {/if}
      <Row
        icon="lock"
        id="line-password"
        label={t('Password')}
        value={status.remembered ? t('Not asked on this computer') : t('Asked each time XkyHold-lx opens')}
        open={() => (app.page = 'password')}
      />
    </div>
  </section>

  <section class="stack tight">
    <h2 class="group-title">{t('App')}</h2>
    <div class="group">
      <Row icon="globe" label={t('Language')} control="lang">
        <select id="lang" value={s.language ?? ''} onchange={(e) => saveSettings({ language: e.currentTarget.value })}>
          <option value="">{t('Same as the system')}</option>
          {#each LANGUAGES as language (language.id)}<option value={language.id}>{language.name}</option>{/each}
        </select>
      </Row>
      <Row icon="theme" label={t('Theme')} control="theme">
        <select id="theme" value={s.theme} onchange={(e) => saveSettings({ theme: e.currentTarget.value })}>
          <option value="system">{t('Same as the system')}</option>
          <option value="light">{t('Light')}</option>
          <option value="dark">{t('Dark')}</option>
        </select>
      </Row>
      <Row
        icon="info"
        id="line-about"
        label={t('Version and updates')}
        value={app.update ? t('Version {v} is available', { v: app.update.version }) : status.version}
        open={() => (app.page = 'about')}
      />
    </div>
  </section>
{/if}

<style>
  .head {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
  }

  .back {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    margin-left: -5px;
    padding: 4px 8px 4px 0;
    font: inherit;
    font-size: 0.9375rem;
    color: var(--accent);
    background: none;
    border: 0;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .back:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  h1:focus {
    outline: none;
  }
</style>

import { withMatchPanel } from '../tests/support/match-panel'
import { createResponsiveBrowserContexts } from '../tests/support/browser-contexts'
import { openSettings, selectClassicSettings } from '../tests/support/settings'
import { setTimeout as delay } from 'node:timers/promises'
import { expect, test, type Page, type Route, type TestInfo } from '@playwright/test'
import { observeBrowserPolicy } from '../tests/support/browser-policy'
import { visibleActor, latestSnapshot, observeGame, type ObservedGame } from '../tests/support/duel'
import { readViewportFits } from '../tests/support/diagnostic-phases'
import { runGuardedLegacyAxeAudit } from '../tests/support/guarded-axe-audit'
import { moveTo } from '../tests/support/movement'
import { startBrowserStallDiagnostics } from '../tests/support/browser-stall-diagnostics'
import { startCaptureWorkloadProfile } from '../tests/support/capture-workload-profile'
import {
  admissionBaseline, disconnectTransport, installTransportProbe, invalidResume,
  moveTakeover, sharedFieldsArePrivate, stopTakeover, takeover, transportDiagnostics,
} from '../tests/support/reconnect'

test.beforeAll(() => {
  expect(process.env.E2E_MATCH_FIXTURE, 'Configure the documented match/reconnect fixture')
    .toBe('arena-v1-matches')
})

async function joinMatch(pages: Page[], games: ObservedGame[]) {
  const [one, two] = pages
  await Promise.all(pages.map((page) => page.goto('/')))
  await one.getByRole('button', { name: 'Create room', exact: true }).click()
  await selectClassicSettings(one, games[0])
  const code = one.getByLabel('Room invitation code', { exact: true })
  await expect(code).toHaveText(/^[A-HJ-NP-Z2-9]{8}$/)
  await two.getByRole('textbox', { name: 'Room code', exact: true }).fill(await code.innerText())
  await two.getByRole('button', { name: 'Join room', exact: true }).click()
  await one.getByRole('button', { name: 'Ready', exact: true }).click()
  await two.getByRole('button', { name: 'Ready', exact: true }).click()
  for (const game of games) await expect.poll(() => latestSnapshot(game)?.room.phase.type).toBe('running')
}

async function holdSessions(page: Page): Promise<() => void> {
  let release!: () => void
  const gate = new Promise<void>((resolve) => { release = resolve })
  const handler = async (route: Route) => { await gate; await route.continue() }
  await page.route('**/api/v1/game/session', handler)
  return release
}

async function assertPublicOnly(pages: Page[]) {
  for (const page of pages) expect(await sharedFieldsArePrivate(page)).toBe(true)
}

const latestRoom = (game: ObservedGame) => game.frames.filter((frame) =>
  frame.type === 'admitted' || frame.type === 'roomState' || frame.type === 'snapshot').at(-1)?.room

async function attachPublicSummary(testInfo: TestInfo, games: ObservedGame[]) {
  await testInfo.attach('reconnect-public-summary', {
    contentType: 'application/json',
    body: JSON.stringify(games.map((game) => ({
      sockets: game.sockets,
      control: game.control,
      commands: game.commands.slice(-128),
      rooms: game.frames.filter((frame) => frame.type === 'roomState' || frame.type === 'snapshot' || frame.type === 'admitted')
        .slice(-60).map((frame) => ({ type: frame.type, room: frame.room })),
    }))),
  })
}

async function auditRecoveryPage(page: Page, index: number, game: ObservedGame,
  instrumentation: {
    diagnostics: ReturnType<typeof startBrowserStallDiagnostics>
    captureProfile: ReturnType<typeof startCaptureWorkloadProfile>
  }, testInfo: TestInfo): Promise<void> {
  const { diagnostics, captureProfile } = instrumentation
  const pageOrdinal = index + 1
  if (index === 0) await captureProfile.begin(page, latestSnapshot(game)!)
  let captureSucceeded = false
  try {
    expect((await diagnostics.phase('axe', pageOrdinal,
      async () => runGuardedLegacyAxeAudit(page))).violations).toEqual([])
    expect(await diagnostics.phase('width', pageOrdinal,
      async () => readViewportFits(page))).toBe(true)
    await diagnostics.screenshot(page, pageOrdinal, async () => page.screenshot({
      path: testInfo.outputPath(`recovery-${index}.png`), fullPage: true,
    }))
    captureSucceeded = true
  } finally {
    if (index === 0) await captureProfile.end(captureSucceeded ? 'success' : 'error')
  }
}

test('a browser restores its full live world and action floor before a fenced takeover', async ({ browser }, testInfo) => {
  const contexts = await createResponsiveBrowserContexts(browser)
  let release: (() => void) | undefined
  const games: ObservedGame[] = []
  const diagnostics = startBrowserStallDiagnostics()
  const captureProfile = startCaptureWorkloadProfile()
  let testFailed = false
  let testFailure: unknown
  let cleanupFailed = false
  let cleanupFailure: unknown
  try {
    const policies = await Promise.all(contexts.map(observeBrowserPolicy))
    const pages = await Promise.all(contexts.map((context) => context.newPage()))
    await Promise.all(pages.map(installTransportProbe))
    await Promise.all(pages.map((page, index) => diagnostics.observePage(
      page, index === 0 ? 'reconnect-primary' : 'reconnect-peer',
    )))
    await captureProfile.install(pages)
    games.push(...pages.map(observeGame))
    const [one] = pages
    await joinMatch(pages, games)
    const canvas = await one.locator('.game-arena__canvas canvas').elementHandle()
    if (!canvas) throw new Error('The initial arena canvas did not initialize')
    const arena = one.getByRole('region', { name: 'Grenadiers courtyard' })
    await arena.click()
    await moveTo(one, games[0], { column: 5, row: 1 })
    const before = latestSnapshot(games[0])!
    const position = visibleActor(before, 'one')!.position
    release = await holdSessions(one)
    await one.keyboard.press('Space')
    await expect.poll(() => latestSnapshot(games[0])!.state.bombs.length, { intervals: [15] }).toBe(1)
    const bomb = latestSnapshot(games[0])!.state.bombs[0]
    await disconnectTransport(one)
    await expect.poll(() => latestSnapshot(games[1])?.room.seats[0].connection.type, { intervals: [15] })
      .toBe('disconnected')
    await release()
    release = undefined
    await expect.poll(async () => (await admissionBaseline(one))?.actionFloor, { intervals: [15] }).toBe(1)
    const restored = (await admissionBaseline(one))!
    expect(restored.roomId).toBe(before.room.roomId)
    expect(restored.seat).toBe('one')
    expect(restored.hasState).toBe(true)
    expect(restored.tick).toBeGreaterThan(before.room.tick)
    expect(restored.positions.find((actor) => actor.seat === 'one')).toEqual({ seat: 'one', ...position })
    expect(restored.bombIds).toContain(bomb.id)
    expect(restored.stableCapability).toBe(true)
    expect(await canvas.evaluate((element) => element.isConnected)).toBe(true)
    await expect(one.locator('.game-arena__canvas canvas')).toHaveCount(1)
    await arena.click()
    await one.keyboard.down('ArrowLeft')
    try {
      await expect.poll(() => visibleActor(latestSnapshot(games[0]), 'one')!.position.x, { intervals: [15] })
        .toBeLessThanOrEqual(2_560)
    } finally { await one.keyboard.up('ArrowLeft') }
    await expect.poll(() => {
      const state = latestSnapshot(games[0])!.state
      return state.bombs.length + state.flames.length
    }).toBe(0)
    expect(latestSnapshot(games[0])!.state.actors[0].alive).toBe(true)

    // Real focus loss must clear held input; key-up after return cannot replay it.
    await arena.click()
    const commandsBeforeBlur = games[0].commands.length
    await one.keyboard.down('ArrowRight')
    await one.getByRole('button', { name: 'Open match panel', exact: true }).focus()
    await expect.poll(() => games[0].commands.slice(commandsBeforeBlur)
      .some((command) => command.type === 'movement' && command.direction === null)).toBe(true)
    await one.keyboard.up('ArrowRight')
    await arena.click()
    await moveTo(one, games[0], { column: 2, row: 1 })
    await one.keyboard.press('Space')
    await expect.poll(() => games[0].commands.filter((command) => command.type === 'manualAction').map((command) => command.actionId))
      .toEqual([1, 2])
    await expect.poll(() => latestSnapshot(games[0])!.state.bombs).toContainEqual(
      expect.objectContaining({ cell: { column: 2, row: 1 }, range: 2 }),
    )
    // Keep the second takeover's authority check independent of the bomb's fuse.
    await moveTo(one, games[0], { column: 5, row: 1 })
    await expect.poll(() => {
      const state = latestSnapshot(games[0])!.state
      return state.bombs.length + state.flames.length
    }).toBe(0)
    expect(latestSnapshot(games[0])!.room.phase.type).toBe('running')
    expect(latestSnapshot(games[0])!.state.actors[0].alive).toBe(true)
    expect(games[0].commands.filter((command) => command.type === 'resumeRoom')).toHaveLength(1)
    expect(await invalidResume(one, 'wrongCapability')).toBe('resumeRejected')
    expect(await invalidResume(one, 'wrongRoom')).toBe('resumeRejected')
    const beforeTakeoverPosition = {
      ...visibleActor(latestSnapshot(games[0]), 'one')!.position,
    }
    expect(Math.floor(beforeTakeoverPosition.x / 1_024)).toBe(5)
    expect(Math.floor(beforeTakeoverPosition.y / 1_024)).toBe(1)
    const replacement = await takeover(one)
    expect(replacement.roomId).toBe(before.room.roomId)
    expect(replacement.seat).toBe('one')
    expect(replacement.actionFloor).toBe(2)
    expect(replacement.stableCapability).toBe(true)
    const takeoverPosition = replacement.positions.find((actor) => actor.seat === 'one')!
    expect(takeoverPosition).toEqual({ seat: 'one', ...beforeTakeoverPosition })
    const takeoverDirection = takeoverPosition.x <= 1_664 ? 'east' : 'west'
    await moveTakeover(one, takeoverDirection)
    try {
      await expect.poll(() => {
        const current = visibleActor(latestSnapshot(games[1]), 'one')?.position.x
        return current !== undefined && (takeoverDirection === 'east'
          ? current > takeoverPosition.x
          : current < takeoverPosition.x)
      }, { intervals: [15] }).toBe(true)
    } catch (error) {
      try { await stopTakeover(one) } catch {
        testInfo.annotations.push({ type: 'takeover-cleanup', description: 'stop-failed-after-movement-error' })
      }
      throw error
    }
    await stopTakeover(one)
    await expect(one.getByText('This seat was resumed in another tab.', { exact: true })).toBeVisible()
    expect(await canvas.evaluate((element) => element.isConnected)).toBe(true)
    await expect(one.locator('.game-arena__canvas canvas')).toBeHidden()
    await expect(one.getByRole('button', { name: 'Create room', exact: true })).toBeEnabled()
    const socketCount = games[0].sockets
    await delay(1_000)
    expect(games[0].sockets).toBe(socketCount)
    await assertPublicOnly(pages)
    await one.getByRole('button', { name: 'Create room', exact: true }).click()
    await expect.poll(async () => (await admissionBaseline(one))?.roomId).not.toBe(before.room.roomId)
    // Reconnect-only experiment: legacy Axe avoids partial-run temporary pages, while
    // the frame guard keeps these audits explicitly scoped to the current document.
    for (const [index, page] of pages.entries()) {
      await auditRecoveryPage(page, index, games[0], { diagnostics, captureProfile }, testInfo)
    }
    expect(games[0].commands.filter((command) => command.type === 'resumeRoom')).toHaveLength(4)
    expect(policies.flatMap((policy) => policy.violations)).toEqual([])
  } catch (error) {
    testFailed = true
    testFailure = error
    try { await attachPublicSummary(testInfo, games) } catch {
      testInfo.annotations.push({
        type: 'reconnect-diagnostics', description: 'public-summary-attachment-failed',
      })
    }
  } finally {
    try { if (release) await release() } catch (error) { cleanupFailed = true; cleanupFailure = error }
    await captureProfile.cleanup()
    await captureProfile.attach(testInfo)
    diagnostics.stop()
    await diagnostics.attach(testInfo, 'reconnect-browser-stall-diagnostics')
    const closed = await Promise.allSettled(contexts.map((context) => context.close()))
    const rejectedClose = closed.find((result) => result.status === 'rejected')
    if (!cleanupFailed && rejectedClose?.status === 'rejected') cleanupFailure = rejectedClose.reason
    cleanupFailed ||= rejectedClose !== undefined
  }
  if (testFailed) {
    if (cleanupFailed) {
      testInfo.annotations.push({ type: 'reconnect-cleanup', description: 'failed-after-test-error' })
    }
    throw testFailure
  }
  if (cleanupFailed) throw cleanupFailure
})

test('two offline tabs stop at the recovery deadline while session requests are held', async ({ browser }, testInfo) => {
  const contexts = await Promise.all([browser.newContext(), browser.newContext()])
  const releases: (() => void)[] = []
  const games: ObservedGame[] = []
  try {
    const policies = await Promise.all(contexts.map(observeBrowserPolicy))
    const pages = await Promise.all(contexts.map((context) => context.newPage()))
    await Promise.all(pages.map(installTransportProbe))
    games.push(...pages.map(observeGame))
    await joinMatch(pages, games)
    for (const page of pages) releases.push(await holdSessions(page))
    const counts = games.map((game) => game.sockets)
    await Promise.all(pages.map(disconnectTransport))
    // Observe the real browser deadline while HTTP remains unavailable. Exact
    // server reservation expiry is covered by the deterministic server tests.
    for (const page of pages) {
      await expect(page.getByText('The game connection ended. Try again.', { exact: true }))
        .toBeVisible({ timeout: 12_000 })
      await expect(page.getByRole('button', { name: 'Create room', exact: true })).toBeEnabled()
    }
    expect(games.map((game) => game.sockets)).toEqual(counts)
    await Promise.all(releases.splice(0).map((release) => release()))
    await delay(1_000)
    expect(games.map((game) => game.sockets)).toEqual(counts)
    expect(games.map((game) => game.commands.filter((command) => command.type === 'resumeRoom').length)).toEqual([0, 0])
    await assertPublicOnly(pages)
    expect(policies.flatMap((policy) => policy.violations)).toEqual([])
  } catch (error) {
    await attachPublicSummary(testInfo, games)
    throw error
  } finally {
    await Promise.all(releases.map((release) => release()))
    await Promise.all(contexts.map((context) => context.close()))
  }
})

test('a terminal transport loss retires the seat without changing the result or blocking rematch',
  async ({ browser }, testInfo) => {
    const contexts = await Promise.all(Array.from({ length: 3 }, () => browser.newContext()))
    const games: ObservedGame[] = []
    let terminalEvidence: unknown
    try {
      const pages = await Promise.all(contexts.map((context) => context.newPage()))
      const [one, two, three] = pages
      await installTransportProbe(two)
      games.push(...pages.map(observeGame))
      await Promise.all(pages.map((page) => page.goto('/')))
      await openSettings(one)
      await one.getByRole('combobox', { name: 'Players', exact: true }).selectOption('3')
      await one.getByRole('button', { name: 'Create custom match', exact: true }).click()
      const invitation = one.getByLabel('Room invitation code', { exact: true })
      await expect(invitation).toHaveText(/^[A-HJ-NP-Z2-9]{8}$/)
      const roomCode = await invitation.innerText()
      for (const page of [two, three]) {
        await page.getByRole('textbox', { name: 'Room code', exact: true }).fill(roomCode)
        await page.getByRole('button', { name: 'Join room', exact: true }).click()
      }
      const settingsRevision = latestRoom(games[0])!.settingsRevision
      await openSettings(one)
      await one.getByRole('button', { name: 'Classic settings', exact: true }).click()
      await one.getByLabel('Round wins needed').selectOption('1')
      await one.getByLabel('Bomb fuse').selectOption('60')
      await one.getByRole('button', { name: 'Apply rules', exact: true }).click()
      await expect.poll(() => {
        const rooms = games.map(latestRoom)
        if (rooms.some((room) => !room)
          || new Set(rooms.map((room) => room!.settingsRevision)).size !== 1
          || rooms.some((room) => room!.settings.winsToFinish !== 1
            || room!.settings.bombFuseTicks !== 60
            || room!.settings.enabledItems.length !== 0
            || room!.settings.environment.stormCloud
            || room!.settings.environment.lairs.enabled)) return null
        return rooms[0]!.settingsRevision
      }).toBeGreaterThan(settingsRevision)
      await Promise.all(pages.map((page) => page.getByRole('button', { name: 'Ready', exact: true }).click()))
      await Promise.all(games.map((game) =>
        expect.poll(() => latestSnapshot(game)?.room.phase.type).toBe('running')))

      await one.getByRole('region', { name: 'Grenadiers courtyard', exact: true }).click()
      await one.keyboard.press('Space')
      await expect.poll(() => visibleActor(latestSnapshot(games[0]), 'one')?.alive).toBe(false)
      expect(latestSnapshot(games[0])?.room.phase.type).toBe('running')
      await two.getByRole('region', { name: 'Grenadiers courtyard', exact: true }).click()
      await two.keyboard.press('Space')
      await Promise.all(games.map((game) =>
        expect.poll(() => latestSnapshot(game)?.room.phase.type).toBe('matchResult')))
      const finalRoom = latestSnapshot(games[2])!.room
      expect(finalRoom.phase).toMatchObject({
        type: 'matchResult', result: { type: 'winner', seat: 'three', reason: 'roundWins' },
      })
      if (finalRoom.phase.type !== 'matchResult') throw new Error('Expected terminal match result')
      await expect.poll(() => latestRoom(games[2])?.tick ?? 0)
        .toBeGreaterThanOrEqual(finalRoom.phase.endedAt + 10)

      const admission = await admissionBaseline(two)
      expect(admission).not.toBeNull()
      const revisionBeforeLoss = latestRoom(games[2])!.revision
      await disconnectTransport(two)
      await expect(two.getByText('This reserved seat is no longer available.', { exact: true })).toBeVisible()
      await expect.poll(async () => (await transportDiagnostics(two)).lastErrorCode).toBe('resumeRejected')
      expect((await admissionBaseline(two))?.index).toBe(admission!.index)
      terminalEvidence = {
        admissionIndex: admission!.index,
        transport: await transportDiagnostics(two),
        peers: [games[0], games[2]].map((game) => {
          const room = latestRoom(game)
          return room && {
            revision: room.revision, tick: room.tick, phase: room.phase,
            seats: room.seats.map(({ seat, occupied, connection }) =>
              ({ seat, occupied, connection })),
          }
        }),
      }

      await expect.poll(() => {
        const room = latestRoom(games[2])
        if (!room || room.revision <= revisionBeforeLoss) return null
        return room.seats.find(({ seat }) => seat === 'two')?.connection.type
      }).toBe('expired')
      const retired = latestRoom(games[2])!
      expect(retired.seats.find(({ seat }) => seat === 'two')).toMatchObject({
        occupied: true, connection: { type: 'expired' },
      })
      expect(retired.phase).toEqual(finalRoom.phase)
      expect(retired.scores).toEqual(finalRoom.scores)
      expect(retired.lastRound).toEqual(finalRoom.lastRound)
      await withMatchPanel(three, () => expect(three.getByRole('list', { name: 'Players', exact: true }))
        .toContainText('Reconnect window ended'))
      await Promise.all([one, three].map((page) =>
        withMatchPanel(page, () => expect(page.getByRole('button', { name: 'Play again', exact: true })).toBeVisible())))
      await Promise.all([one, three].map((page) =>
        withMatchPanel(page, () => page.getByRole('button', { name: 'Play again', exact: true }).click())))
      await Promise.all([games[0], games[2]].map((game) =>
        expect.poll(() => latestRoom(game)?.phase.type).toBe('waiting')))
      expect(latestRoom(games[2])?.seats.find(({ seat }) => seat === 'two')?.connection.type)
        .toBe('expired')
      await assertPublicOnly([two])
    } catch (error) {
      if (terminalEvidence) await testInfo.attach('terminal-loss-public-evidence', {
        contentType: 'application/json', body: JSON.stringify(terminalEvidence),
      })
      await attachPublicSummary(testInfo, games)
      throw error
    } finally {
      await Promise.all(contexts.map((context) => context.close()))
    }
  })

import { Alert, Button, Group, Stack, Text } from '@mantine/core'
import { useMemo, useState } from 'react'
import type { ReactNode } from 'react'
import type { KeyboardBindings } from '../arena/bindings'
import { GameArena } from '../arena/GameArena'
import type { Direction, PresentationDeaths, PresentationOpening } from '../arena/types'
import type { AdmissionIntent, GameClientState } from './client'
import { format, useGameCopy, type GameCopy } from './locale'
import type { GameSettings, MatchInterruptReason, MatchResult, RoomPhase, RoundResult, Seat,
  VisibleActorView } from '../v21/schema'
import { useGameClient } from './useGameClient'
import { ControlsDialog } from './ControlsDialog'
import { bindingsSummary, keyLabel } from './controlLabels'
import { loadControlBindings, saveControlBindings } from './controlPreferences'
import { SoundControl } from '../audio/SoundControl'
import { GameplaySettingsPanel } from './GameplaySettingsPanel'
import { presentSnapshot } from './presentation'
import { ActorDetails, OwnStatusBar } from './OwnStatusBar'
import { OwnPickupNotice } from './OwnPickupNotice'
import { controllersAvailable, isLegacySolo, roomCopy } from './roomControllers'
import { CpuDebugPanel } from './CpuDebugPanel'
import { useCpuDebug } from './useCpuDebug'
import { cpuDebugOptedIn } from './cpuDebugOptIn'
import { SettingsPane } from './SettingsPane'
import { LobbyControls } from './LobbyControls'
import { KeyboardHints } from './KeyboardHints'
import { MatchPanel, MatchPanelToggle } from './MatchPanel'
import { MatchLifecycleControls } from './MatchLifecycleControls'
import { TerminalResultCard } from './TerminalResultCard'
import { rulesNeedReview } from './clientTypes'

export interface GameActions {
  admit(intent: AdmissionIntent): boolean; ready(ready: boolean): boolean
  updateSettings(settings: GameSettings): boolean; rematch(ready: boolean): boolean
  movement(direction: Direction | null): boolean; placeBomb(): boolean; leave(): boolean
  restart(): boolean
}
type SettingsPaneState = { id: string; opened: boolean; onClose: () => void }

function timerTicks(state: GameClientState): number | null {
  const room = state.room
  if (!room) return null
  const phase = room.phase
  if (phase.type === 'countdown') return Math.max(0, phase.endsAt - room.tick)
  if (phase.type === 'result') return Math.max(0, phase.holdUntil - room.tick)
  if (phase.type === 'matchResult') return Math.max(0, phase.rematchAt - room.tick)
  if (phase.type === 'running') return state.snapshot?.state.remainingTicks ?? null
  return null
}

function clock(ticks: number | null): string {
  if (ticks === null) return '--:--'
  const seconds = Math.ceil(ticks / 60)
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`
}

function phaseText(copy: GameCopy, phase: RoomPhase): string {
  if (phase.type === 'countdown') {
    return phase.kind === 'initial' ? copy.phase.initialCountdown : copy.phase.interRoundCountdown
  }
  return copy.phase[phase.type]
}

function reasonText(copy: GameCopy, reason: MatchInterruptReason): string {
  return copy.interruption[reason]
}

function RoundOutcome({ copy, result }: { copy: GameCopy; result: RoundResult }) {
  if (result.type === 'winner') {
    return <Text role="status">{format(copy.roundResult.winner, { player: copy.player[result.seat] })}</Text>
  }
  return <Text role="status">{copy.roundResult[result.reason]}</Text>
}

function MatchOutcome({ copy, result, wins }: { copy: GameCopy; result: MatchResult; wins: number }) {
  if (result.type === 'winner') {
    const template = result.reason === 'roundWins'
      ? copy.matchResult[wins === 1 ? 'roundWinConfigured' : 'roundWinsConfigured']
      : copy.matchResult.forfeit
    return <Text role="status">{format(template, { player: copy.player[result.seat], wins })}</Text>
  }
  if (result.type === 'abandoned') return <Text role="status">{copy.matchResult.abandoned}</Text>
  return <Text role="status">{format(copy.matchResult.interrupted, { reason: reasonText(copy, result.reason) })}</Text>
}

function AuthoritativeOutcome({ state, copy }: { state: GameClientState; copy: GameCopy }) {
  const room = state.room
  if (!room) return null
  if (room.phase.type === 'result' && room.lastRound) return <RoundOutcome copy={copy} result={room.lastRound.result} />
  if (room.phase.type === 'matchResult') return <MatchOutcome copy={copy} result={room.phase.result} wins={room.settings.winsToFinish} />
  if (room.phase.type === 'interrupted') return <Text role="status">{reasonText(copy, room.phase.reason)}</Text>
  return null
}

function WaitingLeave({ state, actions, copy }: {
  state: GameClientState; actions: GameActions; copy: GameCopy
}) {
  if (state.room?.phase.type !== 'waiting') return null
  return <Button variant="subtle" color="dark"
    disabled={state.connection !== 'authenticated' || state.admissionPending}
    loading={state.leavePending} onClick={() => actions.leave()}>{copy.room.leave}</Button>
}

function ArenaOutcome({ state, actions, copy }: {
  state: GameClientState; actions: GameActions; copy: GameCopy
}) {
  return state.room?.phase.type === 'matchResult'
    ? <TerminalResultCard state={state} actions={actions} copy={copy}
      outcome={<AuthoritativeOutcome state={state} copy={copy} />} />
    : <AuthoritativeOutcome state={state} copy={copy} />
}

function seatDescription(state: GameClientState, seat: Seat): keyof GameCopy['seat'] {
  const room = state.room!
  const status = room.seats.find((candidate) => candidate.seat === seat)
  const actor = state.snapshot?.state.actors.find((candidate) => candidate.seat === seat)
  if (status?.connection.type === 'disconnected') return 'disconnected'
  if (status?.connection.type === 'expired') return 'expired'
  else if (status?.occupied && room.phase.type === 'matchResult') {
    return status.rematchReady ? 'rematchReady' : 'rematchNotReady'
  } else if (status?.occupied && actor && ['running', 'result'].includes(room.phase.type)) {
    return actor.alive ? 'alive' : 'eliminated'
  } else if (status?.occupied) return status.ready ? 'ready' : 'notReady'
  return 'open'
}

function visibleActor(state: GameClientState, seat: Seat): VisibleActorView | null {
  const actor = state.snapshot?.state.actors.find((candidate) => candidate.seat === seat)
  return actor?.type === 'visible' ? actor : null
}

function SeatLine({ state, seat, copy }: { state: GameClientState; seat: Seat; copy: GameCopy }) {
  const room = state.room!
  const status = room.seats.find((candidate) => candidate.seat === seat)
  const actor = visibleActor(state, seat)
  const seatState = seatDescription(state, seat)
  const grace = status?.connection.type === 'disconnected'
    ? clock(Math.max(0, status.connection.expiresAt - room.tick)) : null
  return (
    <li className={`seat-line seat-${seat}`}>
      <span className="player-mark" aria-hidden="true" />
      <div className="seat-details">
        <span>
          <strong>{copy.player[seat]}</strong>{state.youSeat === seat ? ` ${copy.you}` : ''}
          <small>{copy.seat[seatState]}</small>
          {grace && <small role="timer">{format(copy.reconnect.grace, { time: grace })}</small>}
        </span>
        {actor && status?.occupied && state.youSeat !== seat && (
          <div className="actor-stats-scroll" role="region" tabIndex={0}
            aria-label={format(copy.stats.label, { player: copy.player[seat] })}>
            <dl className="actor-stats"><ActorDetails actor={actor} copy={copy} /></dl>
          </div>
        )}
      </div>
    </li>
  )
}

function RoomControls({ state, actions, copy, pane }: {
  state: GameClientState; actions: GameActions; copy: GameCopy; pane: SettingsPaneState
}) {
  const room = state.room!
  const boardDimensions = {
    width: room.configuration.board.width, height: room.configuration.board.height,
  }
  const own = room.seats.find((seat) => seat.seat === state.youSeat)
  const connected = own?.connection.type === 'connected' && state.connection === 'authenticated'
  const canReady = room.phase.type === 'waiting'
    || (room.phase.type === 'countdown' && room.phase.kind === 'initial')
  const held = room.phase.type === 'result' && room.tick >= room.phase.holdUntil
    && !controllersAvailable(room)
  const humanVacancy = room.seats.some(({ controller, occupied }) => controller.type === 'human' && !occupied)
  return (
    <div className="room-controls">
      <Text>{format(copy.room.boardSize, boardDimensions)}</Text>
      {room.configuration.cpuDifficulty && <Text>{isLegacySolo(room)
        ? copy.solo.roomDifficulty[room.configuration.cpuDifficulty]
        : format(copy.multiplayer.cpuDifficulty, {
          difficulty: copy.solo[room.configuration.cpuDifficulty],
        })}</Text>}
      {(!room.configuration.cpuDifficulty || humanVacancy) &&
        <div><Text size="sm">{copy.room.invitation}</Text>
          <Text className="room-code" aria-label={copy.room.codeLabel}>{room.roomCode}</Text></div>}
      <Text className="phase-line" aria-live="polite">{phaseText(copy, room.phase)}</Text>
      {held && <Text role="status">{copy.reconnect.resultHeld}</Text>}
      <ol className="seat-list" aria-label={copy.room.players}>
        {room.seats.map(({ seat }) => <SeatLine key={seat} state={state} seat={seat} copy={copy} />)}
      </ol>
      <SettingsPane {...pane} title={copy.settings.title} copy={copy}>
        <GameplaySettingsPanel key={room.settingsRevision} room={room} youSeat={state.youSeat}
          pending={state.settingsPending || state.admissionPending} copy={copy}
          onApply={(settings) => {
            const accepted = actions.updateSettings(settings)
            if (accepted) pane.onClose()
            return accepted
          }} />
      </SettingsPane>
      <Stack gap="sm" className="primary-room-actions">
        {canReady && own && <Button disabled={!connected || state.leavePending || state.admissionPending
          || state.settingsPending || rulesNeedReview(state.failure)}
          onClick={() => actions.ready(!own.ready)}>{own.ready ? copy.room.cancelReady : copy.room.ready}</Button>}
        <WaitingLeave state={state} actions={actions} copy={copy} />
      </Stack>
    </div>
  )
}

function ownActorAlive(state: GameClientState): boolean {
  return Boolean(state.youSeat && visibleActor(state, state.youSeat)?.alive)
}

function gameInputEnabled(state: GameClientState): boolean {
  return state.connection === 'authenticated' && !state.admissionPending && !state.leavePending
    && state.room?.phase.type === 'running' && ownActorAlive(state)
}

function arenaInputEnabled(state: GameClientState, overlayOpen: boolean): boolean {
  return !overlayOpen && gameInputEnabled(state)
}

function activeMatchLayout(state: GameClientState): boolean {
  const phase = state.room?.phase.type
  return phase === 'countdown' || phase === 'running' || phase === 'result' || phase === 'matchResult'
}

function MatchAlerts({ reconnecting, failureText, copy }: {
  reconnecting: boolean | null
  failureText: string
  copy: GameCopy
}) {
  if (!reconnecting && !failureText) return null
  return <div className="match-alerts">
    {reconnecting && <Alert color="yellow" title={copy.reconnect.title}>{copy.reconnect.retrying}</Alert>}
    {failureText && <Alert color="red" title={copy.error.title}>{failureText}</Alert>}
  </div>
}

function ownStatusActor(state: GameClientState): VisibleActorView | null {
  if (state.connection !== 'authenticated' || state.admissionPending || !state.youSeat) return null
  return visibleActor(state, state.youSeat)
}

function arenaFocusHint(state: GameClientState, snapshot: ReturnType<typeof presentSnapshot>,
  bindings: KeyboardBindings, copy: ReturnType<typeof useGameCopy>): string {
  const actor = state.youSeat && snapshot?.state.actors.find(({ seat }) => seat === state.youSeat)
  const bomb = bindings.bomb.map((code) => keyLabel(code, copy)).join(' / ')
  if (actor?.invisibleBombsRemainingTicks && state.room?.settings.enabledItems.includes('remoteBomb')) {
    return format(copy.arena.blindBombHint, { bomb })
  }
  if (actor?.remoteArmed) return format(copy.arena.remoteHint, { bomb })
  return actor?.punchEquipped ? copy.arena.punchHint : copy.arena.focusHint
}

type GamePanelViewProps = {
  state: GameClientState
  actions: GameActions
  developerPanel?: ReactNode
  presentationDeaths?: PresentationDeaths
  presentationOpening?: PresentationOpening | null
}

function transientPanelScope(state: GameClientState, playMode: boolean): string {
  const recovering = state.connection !== 'authenticated' || state.admissionPending
    || Boolean(state.failure)
  const terminal = state.room?.phase.type === 'matchResult'
  return `${playMode}:${state.room?.roomId}:${state.room?.roundId}:${recovering}:${terminal}`
}

function GamePanelContent({ state, actions, developerPanel, presentationDeaths, presentationOpening,
  playMode }: GamePanelViewProps & { playMode: boolean }) {
  const translatedCopy = useGameCopy()
  const copy = useMemo(() => roomCopy(translatedCopy, state.room), [translatedCopy, state.room])
  const [bindings, setBindings] = useState(loadControlBindings)
  const [controlsOpen, setControlsOpen] = useState(false)
  const [settingsOpen, setSettingsOpen] = useState(false)
  const [matchPanelOpen, setMatchPanelOpen] = useState(false)
  const [lifecycleConfirming, setLifecycleConfirming] = useState(false)
  const scope = transientPanelScope(state, playMode)
  const [panelScope, setPanelScope] = useState(scope)
  // Reset only transient panels before committing the new room/round state. Keeping
  // the content mounted preserves the arena renderer, textures and presentation.
  if (panelScope !== scope) {
    setPanelScope(scope)
    setMatchPanelOpen(false)
    setSettingsOpen(false)
    setControlsOpen(false)
    setLifecycleConfirming(false)
  }
  const failureText = state.failure ? copy.error[state.failure as keyof typeof copy.error] : ''
  const enabled = arenaInputEnabled(state,
    controlsOpen || settingsOpen || lifecycleConfirming || (playMode && matchPanelOpen))
  const waitingText = state.room ? phaseText(copy, state.room.phase) : copy.connection[state.connection]
  const round = state.room?.roundNumber
  const reconnecting = state.room && (state.admissionPending
    || ['reconnecting', 'connecting', 'authenticating'].includes(state.connection))
  const arenaSnapshot = useMemo(() => presentSnapshot(state, presentationDeaths, presentationOpening),
    [state, presentationDeaths, presentationOpening])
  const ownActor = ownStatusActor(state)
  const focusHint = arenaFocusHint(state, arenaSnapshot, bindings, copy)
  const updateBindings = (next: KeyboardBindings): void => {
    setBindings(next)
    saveControlBindings(next)
  }
  const settingsId = 'game-settings-pane'
  const settingsPane = { id: settingsId, opened: settingsOpen, onClose: () => setSettingsOpen(false) }
  const matchPanelId = 'match-panel'
  const controlPanel = <>
    <Button className="settings-pane-toggle" variant="light" size="compact-sm"
      aria-controls={settingsId} aria-expanded={settingsOpen}
      onClick={() => setSettingsOpen((opened) => !opened)}>
      {settingsOpen ? copy.panel.hide : copy.panel.open}
    </Button>
    {state.room ? <RoomControls state={state} actions={actions} copy={copy} pane={settingsPane} />
      : <LobbyControls state={state} actions={actions} copy={copy} pane={settingsPane} />}
    {developerPanel}
    {state.connection !== 'disconnected' && !state.room && <Group gap="xs" className="connection-note">
      <span className="connection-dot" aria-hidden="true" /><Text size="sm">{copy.connection[state.connection]}</Text>
    </Group>}
  </>
  return (
    <section className="game-shell" aria-label={copy.label} data-in-room={Boolean(state.room)}
      data-play-mode={playMode}>
      <div className="arena-column">
        <div className="match-strip">
          {state.room?.scores.slice(0, Math.ceil(state.room.scores.length / 2)).map(({ seat, wins }) =>
            <span key={seat} className={`match-score seat-${seat}`} role="group"
              aria-label={format(copy.scoreLabel, { player: copy.player[seat] })}>
              <span className="player-mark" aria-hidden="true" />
              <span>{copy.player[seat]}</span><strong>{wins}</strong></span>)}
          <span className="match-clock"><time aria-label={copy.timer}>{clock(timerTicks(state))}</time>
            <small>{round ? format(copy.room.round, { round }) : copy.room.beforeFirstRound}</small></span>
          {state.room?.scores.slice(Math.ceil(state.room.scores.length / 2)).map(({ seat, wins }) =>
            <span key={seat} className={`match-score seat-${seat}`} role="group"
              aria-label={format(copy.scoreLabel, { player: copy.player[seat] })}>
              <span className="player-mark" aria-hidden="true" />
              <span>{copy.player[seat]}</span><strong>{wins}</strong></span>)}
        </div>
        <MatchAlerts reconnecting={reconnecting} failureText={failureText} copy={copy} />
        <div className="arena-stage">
          <GameArena label={copy.arena.label} waitingText={waitingText} failureText={copy.arena.failure}
            focusHint={focusHint} instructionsId="game-instructions" snapshot={arenaSnapshot}
            youSeat={state.youSeat} enabled={Boolean(enabled)}
            bindings={bindings}
            onDirection={(direction) => actions.movement(direction)} onBomb={() => actions.placeBomb()} />
        </div>
        <div className="match-outcome"><ArenaOutcome state={state} actions={actions} copy={copy} /></div>
        {ownActor && <OwnStatusBar actor={ownActor} copy={copy} />}
        <OwnPickupNotice state={state} copy={copy} />
        <div className="arena-toolbar">
          <p id="game-instructions" className="game-instructions">{bindingsSummary(bindings, copy)}</p>
          <KeyboardHints bindings={bindings} copy={copy} />
          <div className="local-controls">
            <MatchLifecycleControls key={scope} state={state} actions={actions} copy={copy}
              onConfirmingChange={setLifecycleConfirming} />
            <MatchPanelToggle active={playMode} opened={matchPanelOpen} panelId={matchPanelId} copy={copy}
              onToggle={() => setMatchPanelOpen((opened) => !opened)} />
            <Button className="controls-button compact-toolbar-action" variant="subtle" color="dark"
              size="compact-sm" aria-label={copy.controls.open} onClick={() => setControlsOpen(true)}>
              <span className="compact-action-icon" aria-hidden="true">⌨</span>
              <span className="compact-action-label">{copy.controls.open}</span></Button>
            <SoundControl state={state} copy={copy}
              {...(presentationDeaths ? { presentationDeaths } : {})} />
          </div>
        </div>
      </div>
      <MatchPanel active={playMode} opened={matchPanelOpen} panelId={matchPanelId} copy={copy}
        onClose={() => setMatchPanelOpen(false)}>{controlPanel}</MatchPanel>
      <ControlsDialog key={scope} opened={controlsOpen} bindings={bindings} copy={copy}
        onChange={updateBindings} onClose={() => setControlsOpen(false)} />
    </section>
  )
}

export function GamePanelView(props: GamePanelViewProps) {
  const playMode = activeMatchLayout(props.state)
  return <GamePanelContent {...props} playMode={playMode} />
}

export function GamePanel() {
  const [state, client, presentationDeaths, presentationOpening] = useGameClient()
  const debugEnabled = cpuDebugOptedIn(window.location.search)
  const debug = useCpuDebug(state, client, debugEnabled)
  return <GamePanelView state={state} actions={client} presentationDeaths={presentationDeaths}
    presentationOpening={presentationOpening}
    developerPanel={debugEnabled && state.room ? <CpuDebugPanel state={state} debug={debug} /> : null} />
}

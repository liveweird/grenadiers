import { Button, NativeSelect, Text, TextInput, Title } from '@mantine/core'
import { useState } from 'react'
import type { BoardSize, Difficulty, RoomConfiguration } from '../v21/schema'
import type { GameClientState } from './client'
import { DifficultySelector } from './DifficultySelector'
import type { GameActions } from './GamePanel'
import { format, type GameCopy } from './locale'
import { SettingsPane } from './SettingsPane'

const CODE_PATTERN = /^[A-HJ-NP-Z2-9]{8}$/
const BOARD_PRESETS = [{ width: 15, height: 13 }, { width: 13, height: 11 },
  { width: 11, height: 9 }] as const satisfies readonly BoardSize[]
const boardKey = ({ width, height }: BoardSize): string => `${width}x${height}`

interface Props {
  state: GameClientState
  actions: GameActions
  copy: GameCopy
  pane: { id: string; opened: boolean; onClose: () => void }
}

export function LobbyControls({ state, actions, copy, pane }: Props) {
  const [code, setCode] = useState('')
  const [difficulty, setDifficulty] = useState<Difficulty>('standard')
  const [playerCount, setPlayerCount] = useState(2)
  const [board, setBoard] = useState<BoardSize>(BOARD_PRESETS[0])
  const [controllers, setControllers] = useState<Array<'human' | 'cpu'>>(['human', 'human'])
  const busy = state.admissionPending
    || ['connecting', 'authenticating', 'reconnecting'].includes(state.connection)
  const resizeControllers = (count: number): void => {
    if (count < 2 || count > 4) return
    setPlayerCount(count)
    setControllers((current) => Array.from({ length: count }, (_, index) => current[index] ?? 'human'))
  }
  const setController = (index: number, value: string): void => {
    if (index === 0 || (value !== 'human' && value !== 'cpu')) return
    setControllers((current) => current.map((controller, position) => position === index ? value : controller))
  }
  const selectBoard = (value: string): void => {
    const selected = BOARD_PRESETS.find((preset) => boardKey(preset) === value)
    if (selected) setBoard(selected)
  }
  const customConfiguration = (): RoomConfiguration => {
    const hasCpu = controllers.includes('cpu')
    return {
      controllers, cpuDifficulty: hasCpu ? difficulty : null, board,
      environment: { stormCloud: true, lairs: { enabled: true, spawnSeconds: 10, maxLivingMobs: 1 },
        spikePits: { enabled: true, warningTicks: 60, raisedTicks: 300 } },
    } as RoomConfiguration
  }
  return (
    <div className="lobby-controls">
      <header className="lobby-heading">
        <Title order={2}>{copy.lobby.title}</Title>
        <Text>{copy.lobby.explanation}</Text>
      </header>
      <section className="quick-play" aria-labelledby="quick-play-title">
        <Title order={3} id="quick-play-title">{copy.lobby.quickPlay}</Title>
        <Button size="lg" onClick={() => actions.admit({ type: 'create' })} loading={busy}>
          {copy.lobby.create}
        </Button>
        <fieldset className="cpu-play">
          <legend>{copy.solo.label}</legend>
          <DifficultySelector copy={copy} value={difficulty} disabled={busy} onChange={setDifficulty} />
          <Button size="lg" variant="light" disabled={busy}
            onClick={() => actions.admit({ type: 'create', mode: { type: 'solo', difficulty } })}>
            {copy.solo.play}
          </Button>
        </fieldset>
      </section>
      <SettingsPane {...pane} title={copy.multiplayer.title} copy={copy}>
        <fieldset className="custom-match">
          <legend>{copy.multiplayer.title}</legend>
          <NativeSelect label={copy.multiplayer.playerCount} value={String(playerCount)} disabled={busy}
            onChange={(event) => resizeControllers(Number(event.currentTarget.value))}
            data={['2', '3', '4']} />
          <NativeSelect label={copy.multiplayer.boardSize} value={boardKey(board)} disabled={busy}
            onChange={(event) => selectBoard(event.currentTarget.value)}
            data={BOARD_PRESETS.map((preset) => ({
              value: boardKey(preset), label: format(copy.multiplayer.boardDimensions, preset),
            }))} />
          {controllers.slice(1).map((controller, index) => <NativeSelect
            key={index + 1} label={format(copy.multiplayer.controller, { player: index + 2 })}
            value={controller} disabled={busy}
            onChange={(event) => setController(index + 1, event.currentTarget.value)}
            data={[{ value: 'human', label: copy.multiplayer.human },
              { value: 'cpu', label: copy.multiplayer.cpu }]} />)}
          {controllers.includes('cpu') && <DifficultySelector copy={copy} value={difficulty}
            disabled={busy} onChange={setDifficulty} />}
          <Button size="lg" variant="light" disabled={busy} onClick={() => {
            if (actions.admit({ type: 'create', configuration: customConfiguration() })) pane.onClose()
          }}>
            {copy.multiplayer.create}
          </Button>
        </fieldset>
      </SettingsPane>
      <div className="join-rule"><span>{copy.lobby.or}</span></div>
      <form className="join-room" aria-labelledby="join-room-title" onSubmit={(event) => {
        event.preventDefault()
        if (!busy && CODE_PATTERN.test(code)) actions.admit({ type: 'join', roomCode: code })
      }}>
        <Title order={3} id="join-room-title">{copy.lobby.joinTitle}</Title>
        <TextInput name="roomCode" label={copy.lobby.code} value={code} maxLength={8}
          autoComplete="off" autoCapitalize="characters" spellCheck={false}
          onChange={(event) => setCode(event.currentTarget.value.toUpperCase())}
          error={code.length > 0 && !CODE_PATTERN.test(code) ? copy.lobby.codeHint : undefined} />
        <Button type="submit" variant="outline" disabled={busy || !CODE_PATTERN.test(code)}>
          {copy.lobby.join}
        </Button>
      </form>
    </div>
  )
}

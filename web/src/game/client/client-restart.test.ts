import { expect, it, vi } from 'vitest'
import { authenticate, admitted, harness, room } from './testSupport'

it('restarts only after leave acknowledgement and restores nondefault settings before readying', async () => {
  const value = harness()
  const socket = await authenticate(value)
  const first = admitted()
  first.room.settings.winsToFinish = 7
  socket.message(first)

  expect(value.client.restart()).toBe(true)
  expect(value.client.restart()).toBe(false)
  expect(JSON.parse(socket.sent.at(-1)!)).toMatchObject({ type: 'leaveRoom', sequence: 2,
    roomId: first.room.roomId, roundId: first.room.roundId })

  socket.message({ type: 'leftRoom', sequence: 99, roomId: first.room.roomId })
  expect(JSON.parse(socket.sent.at(-1)!)).toMatchObject({ type: 'leaveRoom' })
  socket.message({ type: 'leftRoom', sequence: 2, roomId: first.room.roomId })
  expect(JSON.parse(socket.sent.at(-1)!)).toMatchObject({ type: 'createRoom', sequence: 3,
    configuration: first.room.configuration })

  const fresh = room(1, { type: 'waiting' })
  fresh.roomId = 'd'.repeat(32)
  socket.message({ type: 'admitted', sequence: 3, room: fresh, youSeat: 'one',
    resumeToken: 'e'.repeat(64), lastActionId: null, state: null })
  expect(JSON.parse(socket.sent.at(-1)!)).toMatchObject({ type: 'updateSettings', sequence: 4,
    roomId: fresh.roomId, settings: { winsToFinish: 7 } })
  expect(value.client.getState()).toMatchObject({ admissionPending: false, settingsPending: true })
  expect(value.client.ready(true)).toBe(false)
})

it('clears a restart when the acknowledged leave fails', async () => {
  const value = harness()
  const socket = await authenticate(value)
  socket.message(admitted())
  value.client.restart()
  socket.message({ type: 'error', sequence: 2, code: 'invalidPhase' })
  expect(value.client.getState()).toMatchObject({ leavePending: false, failure: 'invalidPhase' })
  expect(value.client.restart()).toBe(true)
})

it('does not apply stale restart settings after the fresh-room admission fails', async () => {
  const value = harness()
  const socket = await authenticate(value)
  socket.message(admitted())
  value.client.restart()
  socket.message({ type: 'leftRoom', sequence: 2, roomId: value.client.getState().room!.roomId })
  socket.message({ type: 'error', sequence: 3, code: 'capacityReached' })
  expect(value.client.admit({ type: 'create' })).toBe(true)
  const fresh = room(1, { type: 'waiting' }); fresh.roomId = 'f'.repeat(32)
  socket.message({ type: 'admitted', sequence: 4, room: fresh, youSeat: 'one',
    resumeToken: 'e'.repeat(64), lastActionId: null, state: null })
  expect(socket.sent.map((raw) => JSON.parse(raw)).filter(({ type }) => type === 'updateSettings')).toEqual([])
})

it('continues an acknowledged restart after a newer source-room round arrives', async () => {
  const value = harness(); const socket = await authenticate(value); const first = admitted()
  socket.message(first); value.client.restart()
  socket.message({ type: 'roomState', room: room(2, { type: 'running' }, 2) })
  socket.message({ type: 'leftRoom', sequence: 2, roomId: first.room.roomId })
  expect(JSON.parse(socket.sent.at(-1)!)).toMatchObject({ type: 'createRoom', sequence: 3 })
})

it('retries saved settings after reconnecting before restoration acknowledgement', async () => {
  const value = harness(); const socket = await authenticate(value); const first = admitted()
  first.room.settings.winsToFinish = 7; socket.message(first); value.client.restart()
  socket.message({ type: 'leftRoom', sequence: 2, roomId: first.room.roomId })
  const fresh = room(1, { type: 'waiting' }); fresh.roomId = 'd'.repeat(32)
  socket.message({ type: 'admitted', sequence: 3, room: fresh, youSeat: 'one',
    resumeToken: 'e'.repeat(64), lastActionId: null, state: null })
  socket.emit('close')
  value.scheduled[0]!()
  await vi.waitFor(() => expect(value.sockets).toHaveLength(2))
  const resumed = value.sockets[1]!; resumed.emit('open')
  resumed.message({ type: 'authenticated', protocolVersion: 21 })
  resumed.message({ type: 'admitted', sequence: 1, room: fresh, youSeat: 'one',
    resumeToken: 'e'.repeat(64), lastActionId: null, state: null })
  expect(JSON.parse(resumed.sent.at(-1)!)).toMatchObject({ type: 'updateSettings', sequence: 2,
    settings: { winsToFinish: 7 } })
  expect(value.client.ready(true)).toBe(false)
})

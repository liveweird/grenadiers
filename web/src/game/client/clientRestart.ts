import type { GameSettings, RoomConfiguration, RoomView } from '../v21/schema'
import { sameGameSettings } from './clientProtocol'

type Plan = { configuration: RoomConfiguration; settings: GameSettings }

export class RestartCoordinator {
  private sourceRoomId: string | null = null
  private plan: Plan | null = null
  private stage: 'leaving' | 'creating' | 'restoring' | null = null

  get active(): boolean { return this.stage !== null }

  begin(room: RoomView): boolean {
    if (this.active) return false
    this.sourceRoomId = room.roomId
    this.plan = { configuration: room.configuration, settings: room.settings }
    this.stage = 'leaving'
    return true
  }

  acceptedLeave(roomId: string): RoomConfiguration | null {
    if (this.stage !== 'leaving' || roomId !== this.sourceRoomId || !this.plan) return null
    this.stage = 'creating'
    return this.plan.configuration
  }

  settingsToRestore(room: RoomView): GameSettings | null {
    if ((this.stage !== 'creating' && this.stage !== 'restoring') || !this.plan) return null
    if (sameGameSettings(room.settings, this.plan.settings)) { this.clear(); return null }
    this.stage = 'restoring'
    return this.plan.settings
  }

  clear(): void {
    this.sourceRoomId = null
    this.plan = null
    this.stage = null
  }
}

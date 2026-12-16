import { post } from './api'
import { showError, showSuccess } from './Toast'

export type Distribution = 'uniform' | 'zipfian' | 'hotspot'
export type ShardStrategy = 'hash' | 'consistent_hash'

/** Limits of the number of shards accepted by the API. */
export const MIN_SHARDS = 2
export const MAX_SHARDS = 16

/** Experiment settings, kept as strings so they can be bound to inputs. */
export type ExperimentConfig = {
  distribution: Distribution
  n: string
  k: string
  strategy: ShardStrategy
  shards: string
  newShards: string
  repetitions: string
}

export const defaultExperimentConfig: ExperimentConfig = {
  distribution: 'uniform',
  n: '1000000',
  k: '1000',
  strategy: 'hash',
  shards: '4',
  newShards: '2',
  repetitions: '1',
}

/** Whether the value is an integer from `min` to `max`, both included. */
function isIntegerBetween(value: number, min: number, max: number): boolean {
  return Number.isInteger(value) && value >= min && value <= max
}

/**
 * Starts the complete experiment with the given settings.
 */
export async function startExperiment(config: ExperimentConfig): Promise<void> {
  const { distribution, strategy } = config
  const n = Number(config.n)
  const k = Number(config.k)
  const shards = Number(config.shards)
  const newShards = Number(config.newShards)
  const repetitions = Number(config.repetitions)

  if (!isIntegerBetween(n, 1, Infinity)) {
    showError('The number of records must be a positive integer.')
    return
  }
  if (!isIntegerBetween(k, 1, Infinity)) {
    showError('The number of keys must be a positive integer.')
    return
  }
  if (!isIntegerBetween(shards, MIN_SHARDS, MAX_SHARDS)) {
    showError(`The number of shards must be an integer from ${MIN_SHARDS} to ${MAX_SHARDS}.`)
    return
  }
  if (!isIntegerBetween(newShards, 1, MAX_SHARDS)) {
    showError(`The number of new shards must be an integer from 1 to ${MAX_SHARDS}.`)
    return
  }
  if (!isIntegerBetween(repetitions, 1, Infinity)) {
    showError('The number of repetitions must be a positive integer.')
    return
  }

  const started = await post('/experiment', {
    body: {
      seed: { distribution, n, k },
      sharding: { strategy, shards },
      resharding: { shards: newShards },
      repetitions,
    },
    error: 'An error occurred while starting the experiment.',
  })
  if (started) showSuccess('Experiment started.')
}

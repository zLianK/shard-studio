import { useState } from 'react'
import Dropdown, { type DropdownOption } from './Dropdown'
import {
  defaultExperimentConfig,
  MAX_SHARDS,
  MIN_SHARDS,
  startExperiment,
  type Distribution,
  type ShardStrategy,
} from './experiment'
import StartButton from './buttons/StartButton'
import './ExperimentForm.css'

const distributions: DropdownOption<Distribution>[] = [
  { value: 'uniform', label: 'Uniform', description: 'Keys are spread evenly.' },
  { value: 'zipfian', label: 'Zipfian', description: 'A few keys are far more frequent.' },
  { value: 'hotspot', label: 'Hotspot', description: '20% of the keys holds 80% of the rows.' },
]

const strategies: DropdownOption<ShardStrategy>[] = [
  { value: 'hash', label: 'Hash', description: 'The hash of the key picks the shard.' },
  {
    value: 'consistent_hash',
    label: 'Consistent Hash',
    description: 'A hash ring with virtual nodes picks the shard.',
  },
]

type NumberFieldProps = {
  label: string
  value: string
  onChange: (value: string) => void
  min: number
  max?: number
}

/**
 * A labeled input for a whole number.
 */
function NumberField({ label, value, onChange, min, max }: NumberFieldProps) {
  return (
    <label className="experiment-form__field">
      <span>{label}</span>
      <input
        type="number"
        min={min}
        max={max}
        step={1}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </label>
  )
}

/**
 * The form to configure the experiment and start it from beginning to end.
 */
function ExperimentForm() {
  const [config, setConfig] = useState(defaultExperimentConfig)

  return (
    <div className="experiment-form">
      <section className="experiment-form__group">
        <h3 className="experiment-form__title">
          <span className="experiment-form__step">1</span>
          Seeding
        </h3>
        <div className="experiment-form__fields">
          <div className="experiment-form__field">
            <span>Distribution</span>
            <Dropdown
              ariaLabel="Distribution"
              options={distributions}
              value={config.distribution}
              onChange={(distribution) => setConfig({ ...config, distribution })}
            />
          </div>
          <NumberField
            label="Number of records (n)"
            min={1}
            value={config.n}
            onChange={(n) => setConfig({ ...config, n })}
          />
          <NumberField
            label="Key space size (k)"
            min={1}
            value={config.k}
            onChange={(k) => setConfig({ ...config, k })}
          />
        </div>
      </section>

      <div className="experiment-form__row">
        <section className="experiment-form__group">
          <h3 className="experiment-form__title">
            <span className="experiment-form__step">2</span>
            Sharding
          </h3>
          <div className="experiment-form__fields">
            <div className="experiment-form__field">
              <span>Strategy</span>
              <Dropdown
                ariaLabel="Strategy"
                options={strategies}
                value={config.strategy}
                onChange={(strategy) => setConfig({ ...config, strategy })}
              />
            </div>
            <NumberField
              label="Number of shards"
              min={MIN_SHARDS}
              max={MAX_SHARDS}
              value={config.shards}
              onChange={(shards) => setConfig({ ...config, shards })}
            />
          </div>
        </section>

        <section className="experiment-form__group">
          <h3 className="experiment-form__title">
            <span className="experiment-form__step">3</span>
            Resharding
          </h3>
          <div className="experiment-form__fields">
            <NumberField
              label="Additional shards"
              min={1}
              max={MAX_SHARDS}
              value={config.newShards}
              onChange={(newShards) => setConfig({ ...config, newShards })}
            />
          </div>
        </section>
      </div>

      <footer className="experiment-form__footer">
        <label className="experiment-form__repetitions">
          <span className="experiment-form__repetitions-label">Repetitions</span>
          <input
            type="number"
            min={1}
            step={1}
            value={config.repetitions}
            onChange={(event) => setConfig({ ...config, repetitions: event.target.value })}
          />
        </label>
        <StartButton onClick={() => startExperiment(config)} />
      </footer>
    </div>
  )
}

export default ExperimentForm

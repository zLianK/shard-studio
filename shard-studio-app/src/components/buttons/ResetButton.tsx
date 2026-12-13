import { useState } from 'react'
import { post } from '../api'
import './IconButton.css'
import './ResetButton.css'

interface ResetButtonProps {
  path: string
  label: string
  error: string
}

/**
 * A button that resets part of the simulation.
 */
function ResetButton({ path, label, error }: ResetButtonProps) {
  const [loading, setLoading] = useState(false)

  const handleReset = async () => {
    setLoading(true)
    await post(path, { error })
    setLoading(false)
  }

  return (
    <button
      type="button"
      className="icon-button reset-button"
      onClick={handleReset}
      disabled={loading}
      aria-label={label}
      title={label}
    >
      <span
        className={`reset-button__icon${loading ? ' reset-button__icon--spinning' : ''}`}
        aria-hidden="true"
      />
      <span className="reset-button__label">{label}</span>
    </button>
  )
}

export default ResetButton

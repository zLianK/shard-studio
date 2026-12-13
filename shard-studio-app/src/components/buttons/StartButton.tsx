import './StartButton.css'

type StartButtonProps = {
  onClick: () => void
}

/**
 * A highlighted button with a play icon that starts the experiment.
 */
function StartButton({ onClick }: StartButtonProps) {
  return (
    <button type="button" className="start-button" onClick={onClick}>
      Start
      <span className="start-button__icon" aria-hidden="true" />
    </button>
  )
}

export default StartButton

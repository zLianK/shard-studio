import { useEffect, useState } from 'react'
import './Toast.css'

const DURATION_MS = 5000

type ToastKind = 'error' | 'success'

let show: (message: string, kind: ToastKind) => void = () => {}

/**
 * Shows an error toast with the given message.
 *
 * @param message The error message to display.
 */
export function showError(message: string) {
  show(message, 'error')
}

/**
 * Shows a success toast with the given message.
 *
 * @param message The message to display.
 */
export function showSuccess(message: string) {
  show(message, 'success')
}

/**
 * A toast component that displays error and success messages.
 */
function Toast() {
  const [toast, setToast] = useState<{ message: string; kind: ToastKind } | null>(null)
  const [visible, setVisible] = useState(false)

  useEffect(() => {
    show = (message, kind) => {
      setToast({ message, kind })
      setVisible(true)
    }
    return () => {
      show = () => {}
    }
  }, [])

  useEffect(() => {
    if (!visible) return
    const timer = setTimeout(() => setVisible(false), DURATION_MS)
    return () => clearTimeout(timer)
  }, [visible, toast])

  if (!toast) return null

  return (
    <div
      className={`toast toast--${toast.kind} ${visible ? 'toast--in' : 'toast--out'}`}
      role={toast.kind === 'error' ? 'alert' : 'status'}
      onAnimationEnd={() => {
        if (!visible) setToast(null)
      }}
    >
      {toast.message}
    </div>
  )
}

export default Toast

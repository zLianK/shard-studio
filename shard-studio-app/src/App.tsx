import './App.css'
import ThemeButton from './components/buttons/ThemeButton'
import ExperimentForm from './components/ExperimentForm'
import Toast from './components/Toast'

function App() {
  return (
    <main className="app">
      <section className="panel">
        <header className="panel__header">
          <div className="panel__top">
            <div className="panel__brand">
              <img className="panel__logo" src="/favicon.svg" alt="" />
              <h1 className="panel__title">Shard Studio</h1>
            </div>
            <div className="panel__actions">
              <ThemeButton />
            </div>
          </div>
        </header>

        <ExperimentForm />
      </section>
      <Toast />
    </main>
  )
}

export default App
